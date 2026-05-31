pub mod particles;
pub mod starfield;

use bevy::prelude::*;

use crate::state::{AppState, gameplay_running};

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::InGame),
            (starfield::setup_starfield, particles::setup_particle_assets),
        )
        .add_systems(
            Update,
            (
                particles::resolve_exhaust_points,
                particles::spawn_engine_particles,
                particles::spawn_rocket_exhaust,
                particles::update_particles,
                particles::spawn_explosion,
                starfield::materialize_stars,
                starfield::update_starfield,
            )
                .run_if(gameplay_running),
        );
    }
}
