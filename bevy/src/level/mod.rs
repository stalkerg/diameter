pub mod arena;
pub mod mission;
pub mod scripting;

use bevy::prelude::*;

use crate::state::{AppState, PauseKind, PauseState, PlayMode, gameplay_running, scripts_running};

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<scripting::ScriptingEngine>()
            .add_systems(OnEnter(AppState::InGame), setup_level)
            .add_systems(OnExit(AppState::InGame), cleanup_level)
            .add_systems(
                Update,
                scripting::process_script_commands.run_if(scripts_running),
            )
            .add_systems(
                Update,
                arena::arena_check_player_death
                    .run_if(resource_equals(PlayMode::Arena))
                    .run_if(gameplay_running),
            );
    }
}

fn setup_level(
    commands: Commands,
    play_mode: Res<PlayMode>,
    asset_server: Res<AssetServer>,
    mut pause_state: ResMut<PauseState>,
    scripting: ResMut<scripting::ScriptingEngine>,
) {
    pause_state.kind = PauseKind::None;

    match *play_mode {
        PlayMode::Arena => {
            arena::setup_arena(commands, asset_server, scripting);
        }
        PlayMode::Mission => {
            mission::setup_mission(commands, asset_server, scripting);
        }
    }
}

fn cleanup_level(
    mut commands: Commands,
    play_mode: Res<PlayMode>,
    entities: Query<
        Entity,
        Or<(
            With<crate::player::Player>,
            With<crate::ai::behavior::AiBrain>,
            With<crate::vfx::starfield::StarfieldQuadrant>,
            With<crate::vfx::starfield::NebulaBg>,
            With<crate::vfx::particles::Particle>,
            With<crate::combat::projectile::Projectile>,
            With<DirectionalLight>,
        )>,
    >,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }

    match *play_mode {
        PlayMode::Arena => {
            commands.remove_resource::<arena::ArenaState>();
        }
        PlayMode::Mission => {}
    }
}
