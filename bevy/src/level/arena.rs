use bevy::prelude::*;

use crate::ai::behavior::AiBrain;
use crate::combat::weapon::{Firing, Weapon, WeaponKind};
use crate::level::scripting::ScriptingEngine;
use crate::player::Player;
use crate::ship::bundle::*;
use crate::vfx::particles::EngineFlame;

#[derive(Resource)]
pub struct ArenaState {
    pub respawn_timer: Option<Timer>,
}

impl Default for ArenaState {
    fn default() -> Self {
        Self {
            respawn_timer: None,
        }
    }
}

pub fn setup_arena(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut scripting: ResMut<ScriptingEngine>,
) {
    // Spawn player ship
    let player_entity = spawn_ship(&mut commands, &asset_server, ShipKind::Fighter, Vec2::ZERO);
    commands.entity(player_entity).insert((
        Player::default(),
        Faction::Player,
        Name::new("Player"),
        Weapon::new(WeaponKind::Plasma),
        Firing::default(),
        EngineFlame,
    ));

    // Ambient light
    commands.spawn((
        DirectionalLight {
            illuminance: 3000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));

    scripting.schedule_next_script("arena.rhai");
    commands.insert_resource(ArenaState::default());
}

pub fn arena_check_player_death(
    mut arena: ResMut<ArenaState>,
    player_query: Query<Entity, With<Player>>,
    time: Res<Time>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    if player_query.is_empty() {
        // Player is dead
        if arena.respawn_timer.is_none() {
            arena.respawn_timer = Some(Timer::from_seconds(5.0, TimerMode::Once));
        }

        if let Some(ref mut timer) = arena.respawn_timer {
            timer.tick(time.delta());
            if timer.is_finished() {
                // Respawn player
                let entity =
                    spawn_ship(&mut commands, &asset_server, ShipKind::Fighter, Vec2::ZERO);
                commands.entity(entity).insert((
                    Player::default(),
                    Faction::Player,
                    Name::new("Player"),
                    Weapon::new(WeaponKind::Plasma),
                    Firing::default(),
                    EngineFlame,
                ));
                arena.respawn_timer = None;
            }
        }
    }
}

#[allow(dead_code)]
pub fn cleanup_arena(
    mut commands: Commands,
    entities: Query<Entity, Or<(With<Player>, With<AiBrain>)>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<ArenaState>();
}
