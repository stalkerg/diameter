use bevy::prelude::*;
use bevy::scene::SceneRoot;

use crate::movement::body::*;
use crate::movement::collision::Collider;
use crate::ship::stats::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum Faction {
    Player,
    Friendly,
    Enemy,
    Neutral,
}

impl Default for Faction {
    fn default() -> Self {
        Self::Neutral
    }
}

impl Faction {
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "player" => Self::Player,
            "2" | "friendly" | "friend" | "ally" | "allied" => Self::Friendly,
            "3" | "enemy" | "hostile" => Self::Enemy,
            _ => Self::Neutral,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Player => "Player",
            Self::Friendly => "Friendly",
            Self::Enemy => "Enemy",
            Self::Neutral => "Neutral",
        }
    }

    pub fn id(&self) -> i64 {
        match self {
            Self::Player => 1,
            Self::Friendly => 2,
            Self::Enemy => 3,
            Self::Neutral => 4,
        }
    }

    pub fn is_hostile_to(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Enemy, Self::Player)
                | (Self::Enemy, Self::Friendly)
                | (Self::Player, Self::Enemy)
                | (Self::Friendly, Self::Enemy)
        )
    }

    pub fn radar_color(self) -> Color {
        match self {
            Self::Player => Color::srgb(0.2, 0.5, 1.0),
            Self::Friendly => Color::srgb(0.2, 0.9, 0.4),
            Self::Enemy => Color::srgb(1.0, 0.2, 0.2),
            Self::Neutral => Color::srgb(0.8, 0.8, 0.8),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum ShipKind {
    Fighter,
    Interceptor,
    Gunship,
    Freighter,
}

pub struct ShipConfig {
    pub hp: f32,
    pub shield: f32,
    pub shield_regen: f32,
    pub energy: f32,
    pub energy_regen: f32,
    pub max_force: f32,
    pub mass: f32,
    pub turn_speed: f32,
    pub collider_radius: f32,
}

impl ShipKind {
    pub fn base_stats(&self) -> ShipConfig {
        match self {
            ShipKind::Fighter => ShipConfig {
                hp: 20.0,
                shield: 100.0,
                shield_regen: 0.5,
                energy: 100.0,
                energy_regen: 0.6,
                max_force: 13.0,
                mass: 1.0,
                turn_speed: 1.78, // 102 deg/s
                collider_radius: 0.5,
            },
            ShipKind::Interceptor => ShipConfig {
                hp: 60.0,
                shield: 30.0,
                shield_regen: 1.5,
                energy: 80.0,
                energy_regen: 12.0,
                max_force: 18.0,
                mass: 0.7,
                turn_speed: 4.5,
                collider_radius: 0.4,
            },
            ShipKind::Gunship => ShipConfig {
                hp: 200.0,
                shield: 100.0,
                shield_regen: 3.0,
                energy: 150.0,
                energy_regen: 8.0,
                max_force: 8.0,
                mass: 2.0,
                turn_speed: 2.0,
                collider_radius: 0.8,
            },
            ShipKind::Freighter => ShipConfig {
                hp: 300.0,
                shield: 150.0,
                shield_regen: 4.0,
                energy: 200.0,
                energy_regen: 6.0,
                max_force: 5.0,
                mass: 3.0,
                turn_speed: 1.2,
                collider_radius: 1.2,
            },
        }
    }

    pub fn model_path(&self) -> &'static str {
        match self {
            ShipKind::Fighter => "models/ships/fighter.glb#Scene0",
            ShipKind::Interceptor => "models/ships/interceptor.glb#Scene0",
            ShipKind::Gunship => "models/ships/gunship.glb#Scene0",
            ShipKind::Freighter => "models/ships/freighter.glb#Scene0",
        }
    }

    #[allow(dead_code)]
    pub fn color(&self) -> Color {
        match self {
            ShipKind::Fighter => Color::srgb(0.2, 0.6, 1.0),
            ShipKind::Interceptor => Color::srgb(1.0, 0.3, 0.3),
            ShipKind::Gunship => Color::srgb(0.8, 0.5, 0.1),
            ShipKind::Freighter => Color::srgb(0.5, 0.8, 0.3),
        }
    }

    #[allow(dead_code)]
    pub fn emissive(&self) -> LinearRgba {
        match self {
            ShipKind::Fighter => LinearRgba::new(0.4, 1.2, 2.0, 1.0),
            ShipKind::Interceptor => LinearRgba::new(2.0, 0.6, 0.6, 1.0),
            ShipKind::Gunship => LinearRgba::new(1.6, 1.0, 0.2, 1.0),
            ShipKind::Freighter => LinearRgba::new(1.0, 1.6, 0.6, 1.0),
        }
    }
}

pub fn spawn_ship(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    kind: ShipKind,
    position: Vec2,
) -> Entity {
    let config = kind.base_stats();

    commands
        .spawn((
            kind,
            Faction::Neutral,
            Name::new(format!("{:?}", kind)),
            HitPoints::new(config.hp),
            Shield::new(config.shield, config.shield_regen),
            Energy::new(config.energy, config.energy_regen),
            Velocity::default(),
            Thrust {
                power: 0.0,
                max_force: config.max_force,
            },
            Heading {
                turn_speed: config.turn_speed,
                ..default()
            },
            Mass(config.mass),
            Strafe::default(),
            Collider::Circle(config.collider_radius),
            SceneRoot(asset_server.load(kind.model_path())),
            Transform::from_xyz(position.x, position.y, 0.0),
        ))
        .id()
}
