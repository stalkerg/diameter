use bevy::prelude::*;

use crate::ai::behavior::AiBrain;
use crate::player::Player;
use crate::ship::stats::*;

#[derive(Message)]
pub struct DamageEvent {
    pub target: Entity,
    pub attacker: Entity,
    pub amount: f32,
}

#[derive(Message)]
pub struct DeathEvent {
    pub entity: Entity,
    pub killed_by: Entity,
    pub position: Vec3,
}

pub fn apply_damage(
    mut damage_events: MessageReader<DamageEvent>,
    mut query: Query<(&mut HitPoints, Option<&mut Shield>)>,
    mut death_events: MessageWriter<DeathEvent>,
    transforms: Query<&Transform>,
) {
    for event in damage_events.read() {
        let Ok((mut hp, shield)) = query.get_mut(event.target) else {
            continue;
        };

        let mut remaining = event.amount;

        if let Some(mut shield) = shield {
            if shield.current > 0.0 {
                shield.current -= remaining;
                if shield.current < 0.0 {
                    remaining = -shield.current;
                    shield.current = 0.0;
                } else {
                    remaining = 0.0;
                }
            }
        }

        hp.current -= remaining;

        if hp.current <= 0.0 {
            let position = transforms
                .get(event.target)
                .map(|t| t.translation)
                .unwrap_or_default();
            death_events.write(DeathEvent {
                entity: event.target,
                killed_by: event.attacker,
                position,
            });
        }
    }
}

pub fn handle_death(
    mut commands: Commands,
    mut death_events: MessageReader<DeathEvent>,
    mut player_query: Query<&mut Player>,
    mut ai_query: Query<&mut AiBrain>,
) {
    for event in death_events.read() {
        if let Ok(mut player) = player_query.get_mut(event.killed_by) {
            player.kills += 1;
        } else if let Ok(mut brain) = ai_query.get_mut(event.killed_by) {
            brain.kills += 1;
        }

        commands.entity(event.entity).despawn();
    }
}

pub fn regenerate_shield(mut query: Query<&mut Shield>, time: Res<Time>) {
    let dt = time.delta_secs();
    for mut shield in &mut query {
        if shield.current < shield.max {
            shield.current = (shield.current + shield.regen_rate * dt).min(shield.max);
        }
    }
}

pub fn regenerate_energy(mut query: Query<&mut Energy>, time: Res<Time>) {
    let dt = time.delta_secs();
    for mut energy in &mut query {
        if energy.current < energy.max {
            energy.current = (energy.current + energy.regen_rate * dt).min(energy.max);
        }
    }
}
