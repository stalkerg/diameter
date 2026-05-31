pub mod body;
pub mod collision;

use bevy::prelude::*;

use crate::state::gameplay_running;
pub use body::*;
pub use collision::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                update_heading,
                sync_heading_to_transform,
                apply_thrust,
                apply_drag,
                apply_velocity,
                detect_collisions,
            )
                .chain()
                .run_if(gameplay_running),
        );
    }
}
