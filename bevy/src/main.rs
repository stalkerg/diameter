mod ai;
mod audio;
mod camera;
mod combat;
mod level;
mod movement;
mod player;
mod ship;
mod state;
mod ui;
mod vfx;

use bevy::prelude::*;
use state::{AppState, PauseState, PlayMode};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Diameter".to_string(),
                resolution: (1024, 768).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .init_state::<AppState>()
        .init_resource::<PauseState>()
        .insert_resource(PlayMode::default())
        .add_plugins((
            movement::MovementPlugin,
            camera::CameraPlugin,
            ship::ShipPlugin,
            player::PlayerPlugin,
            combat::CombatPlugin,
            ai::AiPlugin,
            vfx::VfxPlugin,
            audio::AudioPlugin,
            ui::UiPlugin,
            level::LevelPlugin,
        ))
        .run();
}
