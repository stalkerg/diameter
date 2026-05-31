use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::camera::{FollowCamera, NEBULA_RENDER_LAYER, STAR_RENDER_LAYER};

#[derive(Component)]
pub struct Star;

#[derive(Component)]
pub struct StarfieldQuadrant {
    pub grid_x: i32,
    pub grid_y: i32,
}

#[derive(Component)]
pub struct NebulaBg;

#[derive(Component)]
pub struct NebulaBgLayer;

const QUADRANT_SIZE: f32 = 40.0;
const STARS_PER_QUADRANT: usize = 80;
const GRID_RADIUS: i32 = 2; // 5x5 grid

/// Shared resources for star meshes and materials
#[derive(Resource)]
pub(crate) struct StarAssets {
    meshes: [Handle<Mesh>; 4],
    materials: [Handle<StandardMaterial>; 4],
}

pub fn setup_starfield(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    // Pre-create shared star mesh+material for 4 size/brightness categories
    let star_sizes = [0.03, 0.06, 0.09, 0.14];
    let star_brightness = [0.4, 0.6, 0.8, 1.0];

    let star_meshes = star_sizes.map(|s| meshes.add(Rectangle::new(s, s)));

    let star_materials = star_brightness.map(|b| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(b, b, b * 1.1, 1.0),
            emissive: LinearRgba::new(b * 2.0, b * 2.0, b * 2.2, 1.0),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    });

    commands.insert_resource(StarAssets {
        meshes: star_meshes,
        materials: star_materials,
    });

    // Initial grid around origin
    for gx in -GRID_RADIUS..=GRID_RADIUS {
        for gy in -GRID_RADIUS..=GRID_RADIUS {
            spawn_quadrant_deferred(&mut commands, gx, gy);
        }
    }

    // Background decoration layers (from arena.xml: 2 layers of sp001/Cloud1 = blue_sphere.png)
    // Original: sprite scale = insca(5) * sca(90) = 450 units
    // Parallax is achieved via perspective projection — layers at different Z depths
    // move at different apparent speeds as the camera pans. No manual parallax needed.
    // Layer 1 (far):  z=-30, full opacity
    // Layer 2 (near): z=-12, alpha=0.5
    let bg_texture: Handle<Image> = asset_server.load("textures/blue_sphere.png");
    let flame_texture: Handle<Image> = asset_server.load("textures/flame.jpg");

    // XML decoration port:
    // - sp001 at z=-30, scale 90 * sprite insca 5 = 450
    // - sp001 at z=-12, alpha 0.5
    // - two additive sp012 flame/nebula sprites at z=-10
    spawn_nebula_layer(
        &mut commands,
        &mut meshes,
        &mut materials,
        bg_texture.clone(),
        Vec3::new(0.0, 0.0, -30.0),
        450.0,
        0.85,
        0.0,
        AlphaMode::Blend,
    );
    spawn_nebula_layer(
        &mut commands,
        &mut meshes,
        &mut materials,
        bg_texture,
        Vec3::new(0.0, 0.0, -12.0),
        450.0,
        0.5,
        0.0,
        AlphaMode::Blend,
    );
    spawn_nebula_layer(
        &mut commands,
        &mut meshes,
        &mut materials,
        flame_texture.clone(),
        Vec3::new(40.0, 0.0, -10.0),
        100.0,
        0.8,
        0.0,
        AlphaMode::Add,
    );
    spawn_nebula_layer(
        &mut commands,
        &mut meshes,
        &mut materials,
        flame_texture,
        Vec3::new(-250.0, 0.0, -10.0),
        100.0,
        0.5,
        90.0_f32.to_radians(),
        AlphaMode::Add,
    );
}

fn spawn_nebula_layer(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
    position: Vec3,
    size: f32,
    alpha: f32,
    rotation_z: f32,
    alpha_mode: AlphaMode,
) {
    commands.spawn((
        NebulaBg,
        NebulaBgLayer,
        Mesh3d(meshes.add(Rectangle::new(size, size))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(texture.clone()),
            base_color: Color::srgba(1.0, 1.0, 1.0, alpha),
            emissive: LinearRgba::new(alpha, alpha, alpha, alpha),
            emissive_texture: Some(texture),
            unlit: true,
            alpha_mode,
            ..default()
        })),
        Transform::from_translation(position).with_rotation(Quat::from_rotation_z(rotation_z)),
        RenderLayers::layer(NEBULA_RENDER_LAYER),
    ));
}

/// Spawns a quadrant marker entity; actual stars are spawned in materialize_stars
fn spawn_quadrant_deferred(commands: &mut Commands, gx: i32, gy: i32) {
    let base_x = gx as f32 * QUADRANT_SIZE;
    let base_y = gy as f32 * QUADRANT_SIZE;

    // Spawn a parent entity for the quadrant
    commands
        .spawn((
            StarfieldQuadrant {
                grid_x: gx,
                grid_y: gy,
            },
            Transform::from_xyz(base_x, base_y, 0.0),
            Visibility::default(),
            RenderLayers::layer(STAR_RENDER_LAYER),
        ))
        .with_children(|parent| {
            // Spawn star placeholder children (no mesh yet, will be materialized)
            for _ in 0..STARS_PER_QUADRANT {
                let x = (rand::random::<f32>() - 0.5) * QUADRANT_SIZE;
                let y = (rand::random::<f32>() - 0.5) * QUADRANT_SIZE;
                let depth = rand::random::<f32>() * 0.8 + 0.2;
                let z = -5.0 - depth * 15.0;
                let category = (rand::random::<u32>() % 4) as usize;

                parent.spawn((
                    Star,
                    StarCategory(category),
                    Transform::from_xyz(x, y, z),
                    Visibility::default(),
                    RenderLayers::layer(STAR_RENDER_LAYER),
                ));
            }
        });
}

#[derive(Component)]
pub(crate) struct StarCategory(usize);

/// System that assigns mesh+material to stars once StarAssets is available
pub(crate) fn materialize_stars(
    mut commands: Commands,
    star_assets: Res<StarAssets>,
    stars: Query<(Entity, &StarCategory), (With<Star>, Without<Mesh3d>)>,
) {
    for (entity, cat) in &stars {
        let idx = cat.0.min(3);
        commands.entity(entity).insert((
            Mesh3d(star_assets.meshes[idx].clone()),
            MeshMaterial3d(star_assets.materials[idx].clone()),
        ));
    }
}

pub fn update_starfield(
    mut commands: Commands,
    camera_query: Query<&Transform, With<FollowCamera>>,
    quadrants: Query<(Entity, &StarfieldQuadrant)>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let cam_x = camera_transform.translation.x;
    let cam_y = camera_transform.translation.y;

    let center_gx = (cam_x / QUADRANT_SIZE).round() as i32;
    let center_gy = (cam_y / QUADRANT_SIZE).round() as i32;

    // Collect existing quadrants
    let mut existing: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
    for (_entity, quad) in &quadrants {
        existing.insert((quad.grid_x, quad.grid_y));
    }

    // Despawn far quadrants
    for (entity, quad) in &quadrants {
        if (quad.grid_x - center_gx).abs() > GRID_RADIUS + 1
            || (quad.grid_y - center_gy).abs() > GRID_RADIUS + 1
        {
            commands.entity(entity).despawn();
        }
    }

    // Spawn missing quadrants
    for gx in (center_gx - GRID_RADIUS)..=(center_gx + GRID_RADIUS) {
        for gy in (center_gy - GRID_RADIUS)..=(center_gy + GRID_RADIUS) {
            if !existing.contains(&(gx, gy)) {
                spawn_quadrant_deferred(&mut commands, gx, gy);
            }
        }
    }
}

// Parallax is handled automatically by perspective projection —
// background layers at z=-30 and z=-12 appear to move at different speeds
// as the camera pans in XY at z=18. No manual update needed.
