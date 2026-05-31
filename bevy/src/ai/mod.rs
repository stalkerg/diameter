pub mod behavior;

use bevy::prelude::*;

pub use behavior::*;

use crate::state::gameplay_running;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, ai_process_tasks.run_if(gameplay_running));
    }
}
