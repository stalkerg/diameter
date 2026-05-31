pub mod input;

use bevy::prelude::*;

use crate::state::gameplay_running;

#[derive(Component, Default)]
pub struct Player {
    pub kills: u32,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                input::player_keyboard_input,
                input::player_mouse_input,
                input::player_weapon_switch,
            )
                .chain()
                .run_if(gameplay_running),
        );
    }
}
