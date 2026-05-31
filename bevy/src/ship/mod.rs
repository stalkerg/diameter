pub mod bundle;
pub mod stats;

use bevy::prelude::*;

#[allow(unused_imports)]
pub use bundle::*;
#[allow(unused_imports)]
pub use stats::*;

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, _app: &mut App) {}
}
