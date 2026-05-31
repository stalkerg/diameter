pub mod damage;
pub mod projectile;
pub mod weapon;

use bevy::prelude::*;

pub use damage::*;
pub use projectile::*;
pub use weapon::*;

use crate::movement::body::update_heading;
use crate::state::{AppState, gameplay_running};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageEvent>()
            .add_message::<DeathEvent>()
            .add_message::<ShotEvent>()
            .add_systems(OnEnter(AppState::InGame), setup_projectile_assets)
            .add_systems(
                Update,
                (
                    tick_weapon_cooldowns,
                    fire_weapons,
                    tick_lifetimes,
                    alpha_fade_projectiles,
                    apply_damage,
                    handle_death,
                    regenerate_shield,
                    regenerate_energy,
                )
                    .chain()
                    .run_if(gameplay_running),
            )
            .add_systems(
                FixedUpdate,
                rocket_homing
                    .before(update_heading)
                    .run_if(gameplay_running),
            );
    }
}
