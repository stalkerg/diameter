use bevy::prelude::*;

use crate::combat::damage::DamageEvent;
use crate::combat::projectile::Projectile;
use crate::movement::body::Velocity;
use crate::ship::bundle::Faction;

#[derive(Component)]
pub enum Collider {
    Circle(f32),
    Line(f32),
}

impl Default for Collider {
    fn default() -> Self {
        Self::Circle(0.5)
    }
}

impl Collider {
    pub fn radius(&self) -> f32 {
        match self {
            Collider::Circle(r) => *r,
            Collider::Line(l) => *l * 0.5,
        }
    }
}

struct ShipCollision {
    entity_a: Entity,
    entity_b: Entity,
    normal: Vec2,
    overlap: f32,
    vel_impulse: Vec2,
}

pub fn detect_collisions(
    mut commands: Commands,
    mut ships: Query<
        (
            Entity,
            &mut Transform,
            &Collider,
            &mut Velocity,
            Option<&Faction>,
        ),
        Without<Projectile>,
    >,
    projectiles: Query<(Entity, &Transform, &Collider, &Projectile)>,
    mut damage_events: MessageWriter<DamageEvent>,
) {
    // Collect ship data for collision detection
    let ship_data: Vec<(Entity, Vec2, f32, Vec2, Faction)> = ships
        .iter()
        .map(|(e, t, c, v, faction)| {
            (
                e,
                t.translation.truncate(),
                c.radius(),
                v.0,
                faction.copied().unwrap_or(Faction::Neutral),
            )
        })
        .collect();

    // Detect ship-ship collisions
    let mut collisions = Vec::new();
    for i in 0..ship_data.len() {
        for j in (i + 1)..ship_data.len() {
            let (ea, pos_a, r_a, vel_a, _) = ship_data[i];
            let (eb, pos_b, r_b, vel_b, _) = ship_data[j];

            let delta = pos_b - pos_a;
            let dist = delta.length();
            let min_dist = r_a + r_b;

            if dist < min_dist && dist > 0.001 {
                let normal = delta / dist;
                let overlap = min_dist - dist;
                let rel_vel = vel_a - vel_b;
                let vel_along_normal = rel_vel.dot(normal);

                if vel_along_normal > 0.0 {
                    continue;
                }

                collisions.push(ShipCollision {
                    entity_a: ea,
                    entity_b: eb,
                    normal,
                    overlap,
                    vel_impulse: normal * vel_along_normal,
                });
            }
        }
    }

    // Apply ship-ship collision responses
    for collision in &collisions {
        if let Ok(mut ship) = ships.get_mut(collision.entity_a) {
            ship.1.translation.x -= collision.normal.x * collision.overlap * 0.5;
            ship.1.translation.y -= collision.normal.y * collision.overlap * 0.5;
            ship.3.0 -= collision.vel_impulse;
        }
        if let Ok(mut ship) = ships.get_mut(collision.entity_b) {
            ship.1.translation.x += collision.normal.x * collision.overlap * 0.5;
            ship.1.translation.y += collision.normal.y * collision.overlap * 0.5;
            ship.3.0 += collision.vel_impulse;
        }
    }

    // Projectile-ship collisions
    for (proj_entity, proj_transform, proj_collider, projectile) in &projectiles {
        let proj_pos = proj_transform.translation.truncate();
        let proj_r = proj_collider.radius();

        for &(ship_entity, ship_pos, ship_r, _, ship_faction) in &ship_data {
            if ship_entity == projectile.owner {
                continue;
            }
            if !projectile.faction.is_hostile_to(ship_faction) {
                continue;
            }

            if proj_pos.distance(ship_pos) < ship_r + proj_r {
                damage_events.write(DamageEvent {
                    target: ship_entity,
                    attacker: projectile.owner,
                    amount: projectile.damage,
                });
                commands.entity(proj_entity).despawn();
                break;
            }
        }
    }
}
