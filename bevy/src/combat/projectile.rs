use bevy::prelude::*;

use crate::combat::weapon::WeaponKind;
use crate::ship::bundle::Faction;

#[derive(Component)]
pub struct Projectile {
    pub owner: Entity,
    pub damage: f32,
    pub kind: WeaponKind,
    pub faction: Faction,
}

#[derive(Component)]
pub struct Lifetime(pub Timer);

pub fn tick_lifetimes(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Lifetime)>,
    time: Res<Time>,
) {
    for (entity, mut lifetime) in &mut query {
        lifetime.0.tick(time.delta());
        if lifetime.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn alpha_fade_projectiles(
    query: Query<(&Projectile, &Lifetime, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (projectile, lifetime, material_handle) in &query {
        match projectile.kind {
            WeaponKind::Plasma | WeaponKind::Laser => {}
            _ => continue,
        }

        let alpha = 1.0 - lifetime.0.fraction();
        if let Some(material) = materials.get_mut(material_handle) {
            material.base_color = material.base_color.with_alpha(alpha);
        }
    }
}
