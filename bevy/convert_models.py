#!/usr/bin/env python3
"""
Convert .3DS models from the original Diameter project to .glb for Bevy.

Applies corrections from the original C++ rendering pipeline:
  1. Coordinate system: assimp converts .3DS Z-up to Y-up automatically.
     We apply Rx(90)*scale to orient models for Bevy's top-down camera:
     nose at +Y, top at +Z (facing camera), right at +X.
  2. ScaleRadius: Per-model scale factor applied to vertices during loading.
  3. Texture embedding: Textures are loaded from data/texture/ and baked into
     the GLB file, since 3DS files reference .PSD but actual textures are .jpg.
  4. No UV V-flip needed: .3DS V=0 at top matches glTF V=0 at top.
  5. The sub-model RT z=90 from models.xml is NOT applied here — it
     compensated the original C++ heading convention (0 deg = left). Bevy
     uses standard math angles (0 = right) with an offset in the heading
     sync system.

Requirements:
    pip install assimp-py pygltflib Pillow numpy

Usage:
    python convert_models.py
"""

import io
import math
import os
import struct
import sys

try:
    import assimp_py
    import numpy as np
    from PIL import Image
except ImportError as e:
    print(f"Error: missing dependency: {e}")
    print("Run: pip install assimp-py pygltflib Pillow numpy")
    sys.exit(1)

# Paths
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
DATA_DIR = os.path.join(SCRIPT_DIR, "..", "data")
ASSETS_DIR = os.path.join(SCRIPT_DIR, "assets")

# Model definitions from models.xml:
#   src_3ds, dst_glb, scale_radius, texture_path (relative to data/)
MODELS = [
    {
        "src": "models/Ships/1_406.3DS",
        "dst": "models/ships/fighter.glb",
        "scale": 0.01,
        "texture": "texture/ship1/S1.jpg",
        # ParticlePos(1,1), ParticlePos2(0,0)
        # GLB nose=-X, so engine=+X. Offset = (ParticlePos.x, ParticlePos2.y, 0)
        "exhaust_pos": [1.0, 0.0, 0.0],
    },
    {
        "src": "models/Ships/ship2/2_628.3DS",
        "dst": "models/ships/interceptor.glb",
        "scale": 0.011,
        "texture": "texture/ship2/S2.jpg",
        # ParticlePos(1,1), ParticlePos2(0,0)
        "exhaust_pos": [1.0, 0.0, 0.0],
    },
    {
        "src": "models/Ships/ship3/3_436.3DS",
        "dst": "models/ships/gunship.glb",
        "scale": 0.01,
        "texture": "texture/ship3/S3.jpg",
        # ParticlePos(0.8,0.8), ParticlePos2(0,0)
        "exhaust_pos": [0.8, 0.0, 0.0],
    },
    {
        "src": "models/Ships/ship4/4_724.3DS",
        "dst": "models/ships/freighter.glb",
        "scale": 0.013,
        "texture": "texture/ship4/S4.jpg",
        # ParticlePos(1,1), ParticlePos2(0,0.85)
        "exhaust_pos": [1.0, 0.85, 0.0],
    },
    {
        "src": "models/Rockets/r01_88.3DS",
        "dst": "models/rockets/rocket1.glb",
        "scale": 0.006,
        "texture": "texture/Rockets/R01s.jpg",
        "cd": (-0.05, 0.25, 0.0),  # from models.xml <CD x="-0.05" y="0.25" z="0"/>
    },
    {
        "src": "models/Rockets/r02_88.3DS",
        "dst": "models/rockets/rocket2.glb",
        "scale": 0.006,
        "texture": "texture/Rockets/R02.jpg",
        # R02.jpg is in OpenGL orientation (vertically flipped vs glTF convention).
        # Rocket1 uses R01s.jpg which is already in correct glTF orientation.
        # R02.jpg needs to be flipped vertically to match.
        "flip_texture": True,
    },
]


def build_transform_matrix(scale: float) -> np.ndarray:
    """Build 4x4 matrix: Rx(90) * scale.

    assimp converts .3DS Z-up to Y-up automatically:
      .3DS (X, Y, Z) → assimp (X, Z, -Y)
    Ship nose (.3DS +Y) → assimp -Z, ship top (.3DS +Z) → assimp +Y.

    For Bevy's top-down camera (at z=18, looking down -Z):
      Rx(90) maps: (x, y, z) → (x, -z, y)
    Result: nose at +Y, top at +Z (facing camera), right at +X.

    The sub-model RT z=90 from models.xml is NOT baked here — it was
    compensating the original C++ heading convention (0°=left). In Bevy,
    sync_heading_to_transform uses (angle - PI/2) offset instead.
    """
    s = scale
    return np.array([
        [s, 0,  0, 0],
        [0, 0, -s, 0],
        [0, s,  0, 0],
        [0, 0,  0, 1],
    ], dtype=np.float32)


def load_texture_as_png_bytes(texture_path: str, flip: bool = False) -> bytes:
    """Load a texture image and return it as PNG bytes for embedding in GLB.

    Args:
        texture_path: Path to the source texture image.
        flip: If True, flip the image vertically. Needed when the texture file
              is in OpenGL orientation (bottom-to-top) rather than glTF's
              top-to-bottom convention.
    """
    img = Image.open(texture_path)
    if flip:
        img = img.transpose(Image.FLIP_TOP_BOTTOM)
    if img.mode != "RGBA":
        img = img.convert("RGBA")
    buf = io.BytesIO()
    img.save(buf, format="PNG")
    return buf.getvalue()


def pad_to_4(data: bytes) -> bytes:
    """Pad byte data to a multiple of 4 bytes (glTF requirement)."""
    remainder = len(data) % 4
    if remainder:
        data += b"\x00" * (4 - remainder)
    return data


def convert_model(model_def: dict) -> bool:
    """Convert a single .3DS model to .glb with all corrections."""
    src_path = os.path.join(DATA_DIR, model_def["src"])
    dst_path = os.path.join(ASSETS_DIR, model_def["dst"])
    tex_path = os.path.join(DATA_DIR, model_def["texture"])
    scale = model_def["scale"]

    if not os.path.exists(src_path):
        print(f"  SKIP: Source not found: {src_path}")
        return False

    if not os.path.exists(tex_path):
        print(f"  WARN: Texture not found: {tex_path}, exporting without texture")
        tex_path = None

    # Load 3DS via assimp
    scene = assimp_py.import_file(src_path, 0)
    mesh = scene.meshes[0]

    # Extract vertex data
    verts = np.array(mesh.vertices, dtype=np.float32).reshape(-1, 3)
    normals = np.array(mesh.normals, dtype=np.float32).reshape(-1, 3)
    indices = np.array(mesh.indices, dtype=np.uint32).reshape(-1, 3)

    # Extract UVs (assimp_py returns num_uv_components[0] floats per vertex)
    if mesh.texcoords and len(mesh.texcoords) > 0:
        n_comp = mesh.num_uv_components[0]  # typically 2 (u,v) or 3 (u,v,w)
        uvs_raw = np.array(mesh.texcoords[0], dtype=np.float32).reshape(-1, n_comp)
        uvs = uvs_raw[:, :2].copy()
    else:
        uvs = np.zeros((len(verts), 2), dtype=np.float32)

    # NOTE: No V-flip needed. The .3DS format uses V=0 at top (same as glTF).
    # In the original game, SDL_image's top-to-bottom pixel order fed into
    # OpenGL's bottom-to-top expectation caused an implicit texture flip,
    # but this was compensated by OpenGL's V=0-at-bottom convention — the two
    # "flips" cancelled out. In glTF, both UV origin and image origin are at
    # the top-left, so .3DS UVs pass through directly.

    # === Apply CD offset from models.xml (in raw .3DS coordinates) ===
    cd = model_def.get("cd", (0.0, 0.0, 0.0))
    if any(c != 0.0 for c in cd):
        verts[:, 0] += cd[0]
        verts[:, 1] += cd[1]
        verts[:, 2] += cd[2]
        print(f"  CD offset: ({cd[0]}, {cd[1]}, {cd[2]})")

    # === Apply Rx(90) * scale transform ===
    transform = build_transform_matrix(scale)
    rot3 = transform[:3, :3]
    verts = (rot3 @ verts.T).T
    # Transform normals (use inverse-transpose for correctness, but since
    # our transform is rotation+uniform_scale, just rotate and renormalize)
    normals = (rot3 @ normals.T).T

    # === Center model in XY plane (visible from top-down camera) ===
    xy_center = (verts[:, :2].min(axis=0) + verts[:, :2].max(axis=0)) / 2.0
    verts[:, 0] -= xy_center[0]
    verts[:, 1] -= xy_center[1]
    print(f"  Centering: offset ({xy_center[0]:.3f}, {xy_center[1]:.3f})")
    norms_len = np.linalg.norm(normals, axis=1, keepdims=True)
    norms_len[norms_len == 0] = 1.0
    normals = normals / norms_len

    # Ensure contiguous float32/uint32
    verts = np.ascontiguousarray(verts, dtype=np.float32)
    normals = np.ascontiguousarray(normals, dtype=np.float32)
    uvs = np.ascontiguousarray(uvs, dtype=np.float32)
    indices = np.ascontiguousarray(indices.flatten(), dtype=np.uint32)

    # Build GLB manually using struct (minimal dependency approach)
    flip_tex = model_def.get("flip_texture", False)
    child_nodes = []
    if "exhaust_pos" in model_def:
        child_nodes.append({
            "name": "exhaust_point",
            "translation": model_def["exhaust_pos"],
        })
    glb_data = build_glb(verts, normals, uvs, indices, tex_path, flip_tex,
                         child_nodes=child_nodes or None)

    os.makedirs(os.path.dirname(dst_path), exist_ok=True)
    with open(dst_path, "wb") as f:
        f.write(glb_data)

    size_kb = len(glb_data) / 1024
    print(f"  OK: {dst_path} ({size_kb:.1f} KB)")
    return True


def build_glb(
    vertices: np.ndarray,
    normals: np.ndarray,
    uvs: np.ndarray,
    indices: np.ndarray,
    texture_path: str | None,
    flip_texture: bool = False,
    child_nodes: list[dict] | None = None,
) -> bytes:
    """Build a complete GLB (Binary glTF 2.0) file.

    Constructs the JSON + binary buffer manually to avoid heavy dependencies.
    """
    import json

    # Binary buffer: indices + vertices + normals + uvs [+ texture image]
    idx_bytes = indices.tobytes()
    vert_bytes = vertices.tobytes()
    norm_bytes = normals.tobytes()
    uv_bytes = uvs.tobytes()

    num_vertices = len(vertices)
    num_indices = len(indices)

    # Compute bounding box for vertices
    v_min = vertices.min(axis=0).tolist()
    v_max = vertices.max(axis=0).tolist()

    # Buffer layout (each section padded to 4 bytes):
    # [indices | vertices | normals | uvs | image_data]
    idx_padded = pad_to_4(idx_bytes)
    vert_padded = pad_to_4(vert_bytes)
    norm_padded = pad_to_4(norm_bytes)
    uv_padded = pad_to_4(uv_bytes)

    offset = 0
    idx_offset = offset
    idx_length = len(idx_bytes)
    offset += len(idx_padded)

    vert_offset = offset
    vert_length = len(vert_bytes)
    offset += len(vert_padded)

    norm_offset = offset
    norm_length = len(norm_bytes)
    offset += len(norm_padded)

    uv_offset = offset
    uv_length = len(uv_bytes)
    offset += len(uv_padded)

    img_padded = b""
    img_offset = 0
    img_length = 0
    if texture_path:
        img_bytes = load_texture_as_png_bytes(texture_path, flip=flip_texture)
        img_padded = pad_to_4(img_bytes)
        img_offset = offset
        img_length = len(img_bytes)
        offset += len(img_padded)

    total_buffer_length = offset

    # Build glTF JSON
    buffer_views = [
        # 0: indices
        {"buffer": 0, "byteOffset": idx_offset, "byteLength": idx_length, "target": 34963},
        # 1: vertices
        {"buffer": 0, "byteOffset": vert_offset, "byteLength": vert_length, "byteStride": 12, "target": 34962},
        # 2: normals
        {"buffer": 0, "byteOffset": norm_offset, "byteLength": norm_length, "byteStride": 12, "target": 34962},
        # 3: uvs
        {"buffer": 0, "byteOffset": uv_offset, "byteLength": uv_length, "byteStride": 8, "target": 34962},
    ]

    accessors = [
        # 0: indices
        {
            "bufferView": 0,
            "componentType": 5125,  # UNSIGNED_INT
            "count": num_indices,
            "type": "SCALAR",
            "max": [int(indices.max())],
            "min": [int(indices.min())],
        },
        # 1: positions
        {
            "bufferView": 1,
            "componentType": 5126,  # FLOAT
            "count": num_vertices,
            "type": "VEC3",
            "max": v_max,
            "min": v_min,
        },
        # 2: normals
        {
            "bufferView": 2,
            "componentType": 5126,
            "count": num_vertices,
            "type": "VEC3",
        },
        # 3: texcoords
        {
            "bufferView": 3,
            "componentType": 5126,
            "count": num_vertices,
            "type": "VEC2",
        },
    ]

    primitive = {
        "attributes": {
            "POSITION": 1,
            "NORMAL": 2,
            "TEXCOORD_0": 3,
        },
        "indices": 0,
    }

    material = {
        "pbrMetallicRoughness": {
            "metallicFactor": 0.0,
            "roughnessFactor": 0.7,
        },
        "name": "default",
    }

    # Build nodes list: node 0 is the mesh, child nodes follow
    root_node = {"mesh": 0}
    nodes = [root_node]

    if child_nodes:
        child_indices = []
        for cnode in child_nodes:
            idx = len(nodes)
            child_indices.append(idx)
            node_def = {"name": cnode["name"]}
            if "translation" in cnode:
                node_def["translation"] = cnode["translation"]
            if "rotation" in cnode:
                node_def["rotation"] = cnode["rotation"]
            nodes.append(node_def)
        root_node["children"] = child_indices

    if texture_path:
        # Add image buffer view (no target, not vertex/index data)
        img_bv_index = len(buffer_views)
        buffer_views.append({
            "buffer": 0,
            "byteOffset": img_offset,
            "byteLength": img_length,
        })

        gltf_json = {
            "asset": {"version": "2.0", "generator": "diameter-converter"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": nodes,
            "meshes": [{"primitives": [primitive]}],
            "accessors": accessors,
            "bufferViews": buffer_views,
            "buffers": [{"byteLength": total_buffer_length}],
            "materials": [material],
            "textures": [{"source": 0, "sampler": 0}],
            "images": [{"bufferView": img_bv_index, "mimeType": "image/png"}],
            "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}],
        }

        material["pbrMetallicRoughness"]["baseColorTexture"] = {"index": 0}
        primitive["material"] = 0
    else:
        gltf_json = {
            "asset": {"version": "2.0", "generator": "diameter-converter"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": nodes,
            "meshes": [{"primitives": [primitive]}],
            "accessors": accessors,
            "bufferViews": buffer_views,
            "buffers": [{"byteLength": total_buffer_length}],
        }

    json_str = json.dumps(gltf_json, separators=(",", ":"))
    # Pad JSON to 4-byte alignment with spaces
    json_bytes = json_str.encode("utf-8")
    json_pad = (4 - len(json_bytes) % 4) % 4
    json_bytes += b" " * json_pad

    # Build binary buffer chunk
    bin_data = idx_padded + vert_padded + norm_padded + uv_padded + img_padded

    # GLB header: magic + version + length
    # JSON chunk: length + type("JSON") + data
    # BIN chunk: length + type("BIN\0") + data
    glb_length = 12 + (8 + len(json_bytes)) + (8 + len(bin_data))

    out = bytearray()
    # GLB header
    out += struct.pack("<I", 0x46546C67)  # magic: glTF
    out += struct.pack("<I", 2)            # version
    out += struct.pack("<I", glb_length)   # total length

    # JSON chunk
    out += struct.pack("<I", len(json_bytes))
    out += struct.pack("<I", 0x4E4F534A)   # "JSON"
    out += json_bytes

    # BIN chunk
    out += struct.pack("<I", len(bin_data))
    out += struct.pack("<I", 0x004E4942)   # "BIN\0"
    out += bin_data

    return bytes(out)


def main():
    print("Diameter Model Converter (.3DS -> .glb)")
    print("Corrections: Rx(90) coordinate fix + ScaleRadius + texture embed")
    print("=" * 60)

    success = 0
    failed = 0

    for model_def in MODELS:
        flip = model_def.get("flip_texture", False)
        print(f"\nConverting: {model_def['src']}")
        print(f"  Scale: {model_def['scale']}, Z-rotation: 90 deg, flip_texture: {flip}")
        print(f"  Texture: {model_def['texture']}")
        try:
            if convert_model(model_def):
                success += 1
            else:
                failed += 1
        except Exception as e:
            print(f"  ERROR: {e}")
            failed += 1

    print(f"\n{'=' * 60}")
    print(f"Done: {success} converted, {failed} failed/skipped")

    if failed > 0:
        print("\nNote: Missing models will use colored primitive shapes as fallback in-game.")


if __name__ == "__main__":
    main()
