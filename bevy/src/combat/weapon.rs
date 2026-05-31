use bevy::prelude::*;
use bevy::scene::SceneRoot;

use crate::combat::projectile::*;
use crate::movement::body::*;
use crate::movement::collision::Collider;
use crate::ship::bundle::Faction;
use crate::ship::stats::Energy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Plasma,
    Laser,
    Rocket,
}

impl WeaponKind {
    pub fn cooldown(&self) -> f32 {
        match self {
            WeaponKind::Plasma => 0.4,
            WeaponKind::Laser => 0.2,
            WeaponKind::Rocket => 1.0,
        }
    }

    pub fn energy_cost(&self) -> f32 {
        match self {
            WeaponKind::Plasma => 5.0,
            WeaponKind::Laser => 3.0,
            WeaponKind::Rocket => 0.0,
        }
    }

    pub fn damage(&self) -> f32 {
        match self {
            WeaponKind::Plasma => 10.0,
            WeaponKind::Laser => 4.0,
            WeaponKind::Rocket => 15.0,
        }
    }

    pub fn speed(&self) -> f32 {
        match self {
            WeaponKind::Plasma => 15.0,
            WeaponKind::Laser => 25.0,
            WeaponKind::Rocket => 5.0,
        }
    }

    pub fn lifetime_secs(&self) -> f32 {
        match self {
            WeaponKind::Plasma | WeaponKind::Laser => 3.0,
            WeaponKind::Rocket => 5.0,
        }
    }

    pub fn collider(&self) -> Collider {
        match self {
            WeaponKind::Plasma => Collider::Circle(0.3),
            WeaponKind::Laser => Collider::Line(1.0),
            WeaponKind::Rocket => Collider::Line(0.5),
        }
    }

    pub fn emissive(&self) -> LinearRgba {
        match self {
            WeaponKind::Plasma => LinearRgba::new(1.0, 4.0, 5.0, 1.0),
            WeaponKind::Laser => LinearRgba::new(5.0, 1.0, 1.0, 1.0),
            WeaponKind::Rocket => LinearRgba::new(3.0, 1.5, 0.5, 1.0),
        }
    }
}

#[derive(Component)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub cooldown: Timer,
}

impl Weapon {
    pub fn new(kind: WeaponKind) -> Self {
        Self {
            cooldown: Timer::from_seconds(kind.cooldown(), TimerMode::Once),
            kind,
        }
    }
}

#[derive(Component, Default)]
pub struct Firing(pub bool);

/// Shared handles for projectile meshes, textures, and scenes.
#[derive(Resource)]
pub struct ProjectileAssets {
    pub plasma_mesh: Handle<Mesh>,
    pub plasma_texture: Handle<Image>,
    pub laser_mesh: Handle<Mesh>,
    pub laser_texture: Handle<Image>,
    pub rocket_scene: Handle<Scene>,
    pub exhaust_mesh: Handle<Mesh>,
    pub exhaust_texture: Handle<Image>,
}

pub fn setup_projectile_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(ProjectileAssets {
        plasma_mesh: meshes.add(Rectangle::new(1.0, 1.0)),
        plasma_texture: asset_server.load("textures/Cloud4.jpg"),
        laser_mesh: meshes.add(Rectangle::new(1.0, 1.0)),
        laser_texture: asset_server.load("textures/Liser1.jpg"),
        rocket_scene: asset_server.load("models/rockets/rocket1.glb#Scene0"),
        exhaust_mesh: meshes.add(Rectangle::new(0.5, 0.5)),
        exhaust_texture: asset_server.load("textures/p1.png"),
    });
}

#[derive(Component)]
pub struct HomingTarget {
    pub target: Entity,
    pub delay_timer: Timer,
    pub max_speed: f32,
}

#[derive(Component)]
pub struct RocketExhaust;

pub fn tick_weapon_cooldowns(mut query: Query<&mut Weapon>, time: Res<Time>) {
    for mut weapon in &mut query {
        weapon.cooldown.tick(time.delta());
    }
}

#[derive(Message)]
pub struct ShotEvent {
    pub position: Vec3,
}

pub fn fire_weapons(
    mut commands: Commands,
    mut query: Query<(
        Entity,
        &Transform,
        &Heading,
        &Velocity,
        Option<&Faction>,
        &mut Weapon,
        &mut Energy,
        &Firing,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    proj_assets: Option<Res<ProjectileAssets>>,
    potential_targets: Query<
        (Entity, &Transform, Option<&Faction>),
        (With<Collider>, Without<Projectile>),
    >,
    mut shot_events: MessageWriter<ShotEvent>,
) {
    let Some(assets) = proj_assets else {
        return;
    };

    for (entity, transform, heading, ship_velocity, faction, mut weapon, mut energy, firing) in
        &mut query
    {
        if !firing.0 {
            continue;
        }

        if !weapon.cooldown.is_finished() {
            continue;
        }

        let cost = weapon.kind.energy_cost();
        if energy.current < cost {
            continue;
        }

        energy.current -= cost;
        weapon.cooldown.reset();

        shot_events.write(ShotEvent {
            position: transform.translation,
        });

        let shooter_faction = faction.copied().unwrap_or(Faction::Neutral);
        let dir = Vec2::new(heading.angle.cos(), heading.angle.sin());
        let pos = transform.translation.truncate() + dir * 1.0;

        match weapon.kind {
            WeaponKind::Plasma => {
                commands.spawn((
                    Projectile {
                        owner: entity,
                        damage: weapon.kind.damage(),
                        kind: weapon.kind,
                        faction: shooter_faction,
                    },
                    Lifetime(Timer::from_seconds(
                        weapon.kind.lifetime_secs(),
                        TimerMode::Once,
                    )),
                    Velocity(ship_velocity.0 + dir * weapon.kind.speed()),
                    weapon.kind.collider(),
                    Mesh3d(assets.plasma_mesh.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color_texture: Some(assets.plasma_texture.clone()),
                        base_color: Color::WHITE.with_alpha(1.0),
                        emissive: weapon.kind.emissive(),
                        emissive_texture: Some(assets.plasma_texture.clone()),
                        alpha_mode: AlphaMode::Add,
                        unlit: true,
                        ..default()
                    })),
                    Transform::from_xyz(pos.x, pos.y, 0.0),
                ));
            }
            WeaponKind::Laser => {
                commands.spawn((
                    Projectile {
                        owner: entity,
                        damage: weapon.kind.damage(),
                        kind: weapon.kind,
                        faction: shooter_faction,
                    },
                    Lifetime(Timer::from_seconds(
                        weapon.kind.lifetime_secs(),
                        TimerMode::Once,
                    )),
                    Velocity(ship_velocity.0 + dir * weapon.kind.speed()),
                    weapon.kind.collider(),
                    Mesh3d(assets.laser_mesh.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color_texture: Some(assets.laser_texture.clone()),
                        base_color: Color::WHITE.with_alpha(1.0),
                        emissive: weapon.kind.emissive(),
                        emissive_texture: Some(assets.laser_texture.clone()),
                        alpha_mode: AlphaMode::Add,
                        unlit: true,
                        ..default()
                    })),
                    // Rotate the quad to align with flight direction
                    Transform::from_xyz(pos.x, pos.y, 0.0)
                        .with_rotation(Quat::from_rotation_z(heading.angle)),
                ));
            }
            WeaponKind::Rocket => {
                // Fire perpendicular to ship (left side)
                let left = Vec2::new(-dir.y, dir.x);
                let rocket_vel = ship_velocity.0 + left * weapon.kind.speed();
                let rocket_angle = left.y.atan2(left.x);

                // Find closest enemy target (not self)
                let ship_pos = transform.translation.truncate();
                let mut best_target = None;
                let mut best_dist = f32::MAX;
                for (target_entity, target_transform, target_faction) in &potential_targets {
                    if target_entity == entity {
                        continue;
                    }
                    let target_faction = target_faction.copied().unwrap_or(Faction::Neutral);
                    if !shooter_faction.is_hostile_to(target_faction) {
                        continue;
                    }
                    let dist = ship_pos.distance(target_transform.translation.truncate());
                    if dist < best_dist {
                        best_dist = dist;
                        best_target = Some(target_entity);
                    }
                }

                let mut rocket = commands.spawn((
                    Projectile {
                        owner: entity,
                        damage: weapon.kind.damage(),
                        kind: weapon.kind,
                        faction: shooter_faction,
                    },
                    Lifetime(Timer::from_seconds(
                        weapon.kind.lifetime_secs(),
                        TimerMode::Once,
                    )),
                    Velocity(rocket_vel),
                    weapon.kind.collider(),
                    SceneRoot(assets.rocket_scene.clone()),
                    Transform::from_xyz(pos.x, pos.y, 0.0),
                    Heading {
                        angle: rocket_angle,
                        target_angle: rocket_angle,
                        turn_speed: 3.316, // ~190 deg/s
                    },
                    RocketExhaust,
                ));

                if let Some(target) = best_target {
                    rocket.insert(HomingTarget {
                        target,
                        delay_timer: Timer::from_seconds(0.5, TimerMode::Once),
                        max_speed: 15.0,
                    });
                }
            }
        }
    }
}

pub fn rocket_homing(
    mut rockets: Query<
        (&mut Velocity, &mut Heading, &mut HomingTarget, &Transform),
        With<Projectile>,
    >,
    targets: Query<&Transform, Without<Projectile>>,
    time: Res<Time<Fixed>>,
) {
    let dt = time.delta_secs();
    for (mut velocity, mut heading, mut homing, rocket_transform) in &mut rockets {
        homing.delay_timer.tick(time.delta());
        if !homing.delay_timer.is_finished() {
            continue;
        }

        let Ok(target_transform) = targets.get(homing.target) else {
            continue;
        };

        let to_target =
            target_transform.translation.truncate() - rocket_transform.translation.truncate();
        if to_target.length() < 0.01 {
            continue;
        }

        let target_angle = to_target.y.atan2(to_target.x);
        heading.target_angle = target_angle;

        // Accelerate toward max speed
        let current_speed = velocity.0.length();
        let new_speed = (current_speed + homing.max_speed * dt).min(homing.max_speed);
        let dir = Vec2::new(heading.angle.cos(), heading.angle.sin());
        velocity.0 = dir * new_speed;
    }
}
