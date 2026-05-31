use bevy::prelude::*;

use crate::ai::behavior::AiBrain;
use crate::combat::weapon::{Firing, Weapon, WeaponKind};
use crate::level::scripting::ScriptingEngine;
use crate::player::Player;
use crate::ship::bundle::*;
use crate::vfx::particles::EngineFlame;

pub fn setup_mission(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut scripting: ResMut<ScriptingEngine>,
) {
    let player_entity = spawn_ship(&mut commands, &asset_server, ShipKind::Fighter, Vec2::ZERO);
    commands.entity(player_entity).insert((
        Player::default(),
        Faction::Player,
        Name::new("Player"),
        Weapon::new(WeaponKind::Plasma),
        Firing::default(),
        EngineFlame,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 3000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));

    let transport = spawn_ship(
        &mut commands,
        &asset_server,
        ShipKind::Freighter,
        Vec2::new(-248.0, -13.0),
    );
    commands.entity(transport).insert((
        Faction::Friendly,
        Name::new("Transport"),
        Weapon::new(WeaponKind::Plasma),
        Firing::default(),
        AiBrain::default(),
        EngineFlame,
    ));

    scripting.schedule_next_script("test_mission1.rhai");
}

#[allow(dead_code)]
pub fn cleanup_mission(
    mut commands: Commands,
    entities: Query<Entity, Or<(With<Player>, With<AiBrain>)>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
