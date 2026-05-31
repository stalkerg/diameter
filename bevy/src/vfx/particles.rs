use bevy::prelude::*;

use crate::combat::damage::DeathEvent;
use crate::combat::weapon::{ProjectileAssets, RocketExhaust};
use crate::movement::body::{Heading, Strafe, Thrust, Velocity};

#[derive(Component)]
pub struct Particle {
    pub lifetime: Timer,
    pub start_color: LinearRgba,
    pub end_color: LinearRgba,
}

#[derive(Component)]
pub struct EngineFlame;

/// Resolved reference to the "exhaust_point" child node in a ship's GLB scene.
/// Inserted automatically by `resolve_exhaust_points` after scene loading.
#[derive(Component)]
pub struct ExhaustPoint(pub Entity);

/// Shared handles for particle/explosion textures and meshes.
#[derive(Resource)]
pub struct ParticleAssets {
    pub p1_mesh: Handle<Mesh>, // p1.png quad (scale 1.5 for engine, 1.0 for explosion)
    pub p1_texture: Handle<Image>, // p1.png
    pub flame_mesh: Handle<Mesh>, // flame.jpg quad (scale 10 for big explosion)
    pub flame_texture: Handle<Image>, // flame.jpg
}

/// Find "exhaust_point" child nodes in loaded GLB scenes and store the reference.
/// Runs every frame until all EngineFlame entities are resolved.
pub fn resolve_exhaust_points(
    mut commands: Commands,
    unresolved: Query<Entity, (With<EngineFlame>, Without<ExhaustPoint>)>,
    children_query: Query<&Children>,
    names: Query<&Name>,
) {
    for entity in &unresolved {
        for descendant in children_query.iter_descendants(entity) {
            if let Ok(name) = names.get(descendant) {
                if name.as_str() == "exhaust_point" {
                    commands.entity(entity).insert(ExhaustPoint(descendant));
                    break;
                }
            }
        }
    }
}

pub fn setup_particle_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(ParticleAssets {
        p1_mesh: meshes.add(Rectangle::new(1.5, 1.5)),
        p1_texture: asset_server.load("textures/p1.png"),
        flame_mesh: meshes.add(Rectangle::new(10.0, 10.0)),
        flame_texture: asset_server.load("textures/flame.jpg"),
    });
}

pub fn spawn_engine_particles(
    mut commands: Commands,
    query: Query<
        (
            &Transform,
            &Heading,
            &Thrust,
            Option<&Strafe>,
            Option<&ExhaustPoint>,
        ),
        With<EngineFlame>,
    >,
    global_transforms: Query<&GlobalTransform>,
    particle_assets: Option<Res<ParticleAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(assets) = particle_assets else {
        return;
    };

    for (transform, heading, thrust, strafe, exhaust_point) in &query {
        // Original: nSpeed = (now_power² + |streif|*0.3) * 6
        let strafe_val = strafe.map(|s| s.0.abs()).unwrap_or(0.0);
        let particle_speed = (thrust.power * thrust.power + strafe_val * 0.3) * 6.0;

        if particle_speed < 0.1 {
            continue;
        }

        let dir = Vec2::new(heading.angle.cos(), heading.angle.sin());

        // Use resolved exhaust_point node from GLB, fallback to hardcoded offset
        let pos = if let Some(ep) = exhaust_point {
            if let Ok(gt) = global_transforms.get(ep.0) {
                gt.translation().truncate()
            } else {
                transform.translation.truncate() - dir * 0.8
            }
        } else {
            transform.translation.truncate() - dir * 0.8
        };

        // Original: fSpeed_x=400, fSpeed_y=400 → spread ±0.2 on direction vector
        // Original pool: 30 particles, life 0.6s → ~50/s spawn rate → 1 per frame at 60fps
        let spread = 0.4;
        let offset = Vec2::new(
            (rand::random::<f32>() - 0.5) * spread,
            (rand::random::<f32>() - 0.5) * spread,
        );
        // In C++ direction points backward from nose; in Bevy dir points forward.
        // Particles must fly backward (away from exhaust), so use -dir.
        let particle_dir = Vec2::new(-dir.x + offset.x, -dir.y + offset.y);
        let particle_vel = particle_dir * particle_speed;

        // Original: start_color(1, 0.8, 1, 1) → end_color(1, 0, 0, 0)
        let start = LinearRgba::new(1.0, 0.8, 1.0, 1.0);

        commands.spawn((
            Particle {
                lifetime: Timer::from_seconds(0.6, TimerMode::Once),
                start_color: start,
                end_color: LinearRgba::new(1.0, 0.0, 0.0, 0.0),
            },
            Mesh3d(assets.p1_mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(assets.p1_texture.clone()),
                base_color: Color::LinearRgba(start),
                emissive: start,
                emissive_texture: Some(assets.p1_texture.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                ..default()
            })),
            Transform::from_xyz(pos.x, pos.y, 0.2),
            Velocity(particle_vel),
        ));
    }
}

pub fn spawn_explosion(
    mut commands: Commands,
    mut death_events: MessageReader<DeathEvent>,
    velocities: Query<&Velocity>,
    particle_assets: Option<Res<ParticleAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(assets) = particle_assets else {
        return;
    };

    for event in death_events.read() {
        let pos = event.position;
        // Inherit velocity from dying entity
        let inherited_vel = velocities
            .get(event.entity)
            .map(|v| v.0)
            .unwrap_or(Vec2::ZERO);

        // Layer 1: small particles (sp011 = p1.png, scale 1.0)
        // 100 particles, speed=2, fSpeed_s=1, life=5s
        // color: (1, 0.5, 0.5, 1) → (1, 0, 0, 0)
        for _ in 0..100 {
            let angle = rand::random::<f32>() * std::f32::consts::TAU;
            // Original: speed = nSpeed + random * fSpeed_s = 2 + rand(-1..1)*1
            let speed = 2.0 + (rand::random::<f32>() - 0.5) * 2.0;
            let dir = Vec2::new(angle.cos(), angle.sin());

            let start = LinearRgba::new(1.0, 0.5, 0.5, 1.0);

            commands.spawn((
                Particle {
                    lifetime: Timer::from_seconds(5.0, TimerMode::Once),
                    start_color: start,
                    end_color: LinearRgba::new(1.0, 0.0, 0.0, 0.0),
                },
                Mesh3d(assets.p1_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color_texture: Some(assets.p1_texture.clone()),
                    base_color: Color::LinearRgba(start),
                    emissive: start,
                    emissive_texture: Some(assets.p1_texture.clone()),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    ..default()
                })),
                Transform::from_xyz(pos.x, pos.y, pos.z),
                Velocity(inherited_vel + dir * speed),
            ));
        }

        // Layer 2: big flame (sp012 = flame.jpg, scale 10)
        // 30 particles, speed=3, fSpeed_s=0, life=2s
        // color: (0, 0, 1, 1) → (0, 0, 1, 0) (blue fade out)
        for _ in 0..30 {
            let angle = rand::random::<f32>() * std::f32::consts::TAU;
            let speed = 3.0;
            let dir = Vec2::new(angle.cos(), angle.sin());

            let start = LinearRgba::new(0.0, 0.0, 1.0, 1.0);

            commands.spawn((
                Particle {
                    lifetime: Timer::from_seconds(2.0, TimerMode::Once),
                    start_color: start,
                    end_color: LinearRgba::new(0.0, 0.0, 1.0, 0.0),
                },
                Mesh3d(assets.flame_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color_texture: Some(assets.flame_texture.clone()),
                    base_color: Color::LinearRgba(start),
                    emissive: start,
                    emissive_texture: Some(assets.flame_texture.clone()),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    ..default()
                })),
                Transform::from_xyz(pos.x, pos.y, pos.z),
                Velocity(inherited_vel + dir * speed),
            ));
        }
    }
}

pub fn spawn_rocket_exhaust(
    mut commands: Commands,
    query: Query<(&Transform, &Heading, &Velocity), With<RocketExhaust>>,
    proj_assets: Option<Res<ProjectileAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(assets) = proj_assets else {
        return;
    };

    for (transform, heading, velocity) in &query {
        let dir = Vec2::new(heading.angle.cos(), heading.angle.sin());
        let pos = transform.translation.truncate() - dir * 0.5;

        let spread = 0.2;
        for _ in 0..2 {
            let offset = Vec2::new(
                (rand::random::<f32>() - 0.5) * spread,
                (rand::random::<f32>() - 0.5) * spread,
            );
            let particle_vel = -dir * 2.0 + velocity.0 * 0.2 + offset * 1.5;

            // Original rocket exhaust: cyan(0.7, 0.7, 1, 1) → red(1, 0, 0, 0)
            let start = if rand::random::<bool>() {
                LinearRgba::new(0.7, 0.7, 1.0, 1.0)
            } else {
                LinearRgba::new(1.0, 0.3, 0.1, 1.0)
            };

            commands.spawn((
                Particle {
                    lifetime: Timer::from_seconds(0.6, TimerMode::Once),
                    start_color: start,
                    end_color: LinearRgba::new(1.0, 0.0, 0.0, 0.0),
                },
                Mesh3d(assets.exhaust_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color_texture: Some(assets.exhaust_texture.clone()),
                    base_color: Color::LinearRgba(start),
                    emissive: start,
                    emissive_texture: Some(assets.exhaust_texture.clone()),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    ..default()
                })),
                Transform::from_xyz(pos.x + offset.x, pos.y + offset.y, 0.0),
                Velocity(particle_vel),
            ));
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Particle, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
) {
    for (entity, mut particle, material_handle) in &mut query {
        particle.lifetime.tick(time.delta());
        if particle.lifetime.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }

        // Interpolate color from start to end over lifetime
        let frac = particle.lifetime.fraction();
        let color = LinearRgba::new(
            particle.start_color.red + (particle.end_color.red - particle.start_color.red) * frac,
            particle.start_color.green
                + (particle.end_color.green - particle.start_color.green) * frac,
            particle.start_color.blue
                + (particle.end_color.blue - particle.start_color.blue) * frac,
            particle.start_color.alpha
                + (particle.end_color.alpha - particle.start_color.alpha) * frac,
        );
        if let Some(material) = materials.get_mut(material_handle) {
            material.base_color = Color::LinearRgba(color);
            material.emissive = color;
        }
    }
}
