pub mod credits;
pub mod dialog;
pub mod hud;
pub mod main_menu;
pub mod options;
pub mod pause_menu;

use bevy::prelude::*;

use crate::state::{AppState, gameplay_running, in_gameplay, pause_menu_open};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<dialog::DialogBox>()
            .init_resource::<options::GameSettings>()
            .add_systems(OnEnter(AppState::MainMenu), main_menu::setup_main_menu)
            .add_systems(
                Update,
                main_menu::handle_menu_buttons.run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(OnEnter(AppState::Options), options::setup_options)
            .add_systems(
                Update,
                (
                    options::handle_options_buttons,
                    options::handle_options_checkboxes,
                )
                    .run_if(in_state(AppState::Options)),
            )
            .add_systems(OnEnter(AppState::Credits), credits::setup_credits)
            .add_systems(
                Update,
                credits::handle_credits_buttons.run_if(in_state(AppState::Credits)),
            )
            .add_systems(
                OnEnter(AppState::InGame),
                (
                    hud::setup_hud,
                    dialog::setup_dialog,
                    pause_menu::setup_pause_menu,
                ),
            )
            .add_systems(
                Update,
                (
                    pause_menu::sync_pause_menu_visibility.run_if(in_gameplay),
                    pause_menu::handle_pause_buttons.run_if(pause_menu_open),
                ),
            )
            .add_systems(
                Update,
                (hud::update_hud, hud::update_radar).run_if(gameplay_running),
            )
            .add_systems(
                Update,
                (
                    dialog::update_dialog_visibility,
                    dialog::handle_dialog_buttons,
                )
                    .run_if(in_gameplay),
            );
    }
}
