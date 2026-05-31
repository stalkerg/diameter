use std::collections::VecDeque;

use bevy::prelude::*;

use crate::combat::weapon::Firing;
use crate::movement::body::*;
use crate::movement::collision::Collider;

#[derive(Component)]
pub struct AiBrain {
    pub tasks: VecDeque<AiTask>,
    pub kills: u32,
}

impl Default for AiBrain {
    fn default() -> Self {
        Self {
            tasks: VecDeque::new(),
            kills: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub enum AiTask {
    #[allow(dead_code)]
    GoTo(Vec2),
    Attack(Entity),
    Follow(Entity),
    #[allow(dead_code)]
    FaceToward(Vec2),
}

pub fn ai_process_tasks(
    mut ai_query: Query<(
        Entity,
        &mut AiBrain,
        &mut Thrust,
        &mut Heading,
        &Transform,
        &mut Firing,
    )>,
    target_query: Query<&Transform>,
    all_transforms: Query<(Entity, &Transform, &Collider)>,
) {
    for (entity, mut brain, mut thrust, mut heading, transform, mut firing) in &mut ai_query {
        firing.0 = false;
        thrust.power = 0.0;

        let Some(task) = brain.tasks.front().cloned() else {
            continue;
        };

        let pos = transform.translation.truncate();

        match task {
            AiTask::GoTo(target) => {
                let delta = target - pos;
                let dist = delta.length();

                if dist < 1.0 {
                    brain.tasks.pop_front();
                    continue;
                }

                heading.target_angle = delta.y.atan2(delta.x);

                // Obstacle avoidance
                let forward = Vec2::new(heading.angle.cos(), heading.angle.sin());
                let mut avoid = false;
                for (other_entity, other_transform, other_collider) in &all_transforms {
                    if other_entity == entity {
                        continue;
                    }
                    let other_pos = other_transform.translation.truncate();
                    let to_other = other_pos - pos;
                    let ahead_dist = to_other.dot(forward);
                    if ahead_dist > 0.5 && ahead_dist < 5.0 {
                        let lateral = (to_other - forward * ahead_dist).length();
                        if lateral < other_collider.radius() + 1.5 {
                            // Avoid: add waypoint to the side
                            let side = Vec2::new(-forward.y, forward.x);
                            let waypoint = other_pos + side * (other_collider.radius() + 2.0);
                            brain.tasks.push_front(AiTask::GoTo(waypoint));
                            avoid = true;
                            break;
                        }
                    }
                }

                if !avoid {
                    thrust.power = 1.0;
                }
            }
            AiTask::Attack(target_entity) => {
                let Ok(target_transform) = target_query.get(target_entity) else {
                    brain.tasks.pop_front();
                    continue;
                };

                let target_pos = target_transform.translation.truncate();
                let delta = target_pos - pos;
                let dist = delta.length();

                // Lead target (simple prediction)
                heading.target_angle = delta.y.atan2(delta.x);

                if dist > 13.0 {
                    thrust.power = 1.0;
                } else if dist > 5.0 {
                    thrust.power = 0.5;
                } else {
                    thrust.power = 0.0;
                }

                // Check aim alignment
                let aim_dir = Vec2::new(heading.angle.cos(), heading.angle.sin());
                let to_target = delta.normalize_or_zero();
                let dot = aim_dir.dot(to_target);

                if dist < 13.0 && dot > 0.95 {
                    firing.0 = true;
                }
            }
            AiTask::Follow(target_entity) => {
                let Ok(target_transform) = target_query.get(target_entity) else {
                    brain.tasks.pop_front();
                    continue;
                };

                let target_pos = target_transform.translation.truncate();
                let delta = target_pos - pos;
                let dist = delta.length();

                heading.target_angle = delta.y.atan2(delta.x);

                if dist > 5.0 {
                    thrust.power = (dist / 10.0).min(1.0);
                } else {
                    thrust.power = 0.0;
                }
            }
            AiTask::FaceToward(target) => {
                let delta = target - pos;
                heading.target_angle = delta.y.atan2(delta.x);

                let diff = (heading.target_angle - heading.angle).abs();
                if diff < 0.1 || diff > std::f32::consts::TAU - 0.1 {
                    brain.tasks.pop_front();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::movement::collision::Collider;

    #[test]
    fn attack_task_can_target_another_ai_entity() {
        let mut app = App::new();
        app.add_systems(Update, ai_process_tasks);

        let target = app
            .world_mut()
            .spawn((
                AiBrain::default(),
                Transform::from_xyz(20.0, 0.0, 0.0),
                Collider::Circle(1.0),
            ))
            .id();

        let attacker = app
            .world_mut()
            .spawn((
                AiBrain {
                    tasks: vec![AiTask::Attack(target)].into(),
                    kills: 0,
                },
                Thrust::default(),
                Heading::default(),
                Transform::default(),
                Firing::default(),
                Collider::Circle(1.0),
            ))
            .id();

        app.update();

        let brain = app.world().get::<AiBrain>(attacker).unwrap();
        assert!(
            matches!(brain.tasks.front(), Some(AiTask::Attack(entity)) if *entity == target),
            "attack task should not be dropped when the target also has AiBrain"
        );

        let thrust = app.world().get::<Thrust>(attacker).unwrap();
        assert!(thrust.power > 0.0, "attacker should move toward AI target");
    }
}
