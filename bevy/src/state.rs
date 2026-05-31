use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    Options,
    Credits,
    InGame,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayMode {
    #[default]
    Arena,
    Mission,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PauseState {
    pub kind: PauseKind,
}

impl PauseState {
    pub fn is_paused(&self) -> bool {
        self.kind != PauseKind::None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PauseKind {
    #[default]
    None,
    Menu,
    Dialog,
}

pub fn in_gameplay(app_state: Res<State<AppState>>) -> bool {
    *app_state.get() == AppState::InGame
}

pub fn gameplay_running(app_state: Res<State<AppState>>, pause_state: Res<PauseState>) -> bool {
    *app_state.get() == AppState::InGame && !pause_state.is_paused()
}

pub fn scripts_running(app_state: Res<State<AppState>>, pause_state: Res<PauseState>) -> bool {
    *app_state.get() == AppState::InGame && pause_state.kind != PauseKind::Menu
}

pub fn pause_menu_open(app_state: Res<State<AppState>>, pause_state: Res<PauseState>) -> bool {
    *app_state.get() == AppState::InGame && pause_state.kind == PauseKind::Menu
}
