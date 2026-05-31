use bevy::prelude::*;

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct Thrust {
    pub power: f32,
    pub max_force: f32,
}

impl Default for Thrust {
    fn default() -> Self {
        Self {
            power: 0.0,
            max_force: 10.0,
        }
    }
}

#[derive(Component)]
pub struct Heading {
    pub angle: f32,
    pub target_angle: f32,
    pub turn_speed: f32,
}

impl Default for Heading {
    fn default() -> Self {
        Self {
            angle: 0.0,
            target_angle: 0.0,
            turn_speed: 3.0,
        }
    }
}

#[derive(Component)]
pub struct Mass(pub f32);

impl Default for Mass {
    fn default() -> Self {
        Self(1.0)
    }
}

#[derive(Component, Default)]
pub struct Strafe(pub f32);

pub fn update_heading(mut query: Query<&mut Heading>, time: Res<Time<Fixed>>) {
    let dt = time.delta_secs();
    for mut heading in &mut query {
        let mut diff = heading.target_angle - heading.angle;
        while diff > std::f32::consts::PI {
            diff -= 2.0 * std::f32::consts::PI;
        }
        while diff < -std::f32::consts::PI {
            diff += 2.0 * std::f32::consts::PI;
        }

        let max_turn = heading.turn_speed * dt;
        heading.angle += diff.clamp(-max_turn, max_turn);
        heading.angle = heading.angle.rem_euclid(2.0 * std::f32::consts::PI);
    }
}

pub fn apply_thrust(
    mut query: Query<(&mut Velocity, &Thrust, &Heading, &Mass, Option<&Strafe>)>,
    time: Res<Time<Fixed>>,
) {
    let dt = time.delta_secs();
    for (mut vel, thrust, heading, mass, strafe) in &mut query {
        let dir = Vec2::new(heading.angle.cos(), heading.angle.sin());
        let force = dir * thrust.power * thrust.max_force;
        vel.0 += force / mass.0 * dt;

        if let Some(strafe) = strafe {
            if strafe.0.abs() > 0.001 {
                let side = Vec2::new(-dir.y, dir.x);
                let strafe_force = side * strafe.0 * thrust.max_force * 0.5;
                vel.0 += strafe_force / mass.0 * dt;
            }
        }
    }
}

pub fn apply_drag(mut query: Query<(&mut Velocity, &Mass)>, time: Res<Time<Fixed>>) {
    let dt = time.delta_secs();
    for (mut vel, mass) in &mut query {
        let drag = mass.0 / 2.0;
        let drag_amount = vel.0 * drag * dt;
        vel.0 -= drag_amount;
    }
}

pub fn sync_heading_to_transform(mut query: Query<(&Heading, &mut Transform)>) {
    for (heading, mut transform) in &mut query {
        // GLB models have nose along -X (.3DS convention for these models).
        // heading.angle uses standard math convention: 0 = right (+X).
        // Adding PI flips the model so -X nose aligns with heading direction.
        transform.rotation = Quat::from_rotation_z(heading.angle + std::f32::consts::PI);
    }
}

pub fn apply_velocity(mut query: Query<(&mut Transform, &Velocity)>, time: Res<Time<Fixed>>) {
    let dt = time.delta_secs();
    for (mut transform, vel) in &mut query {
        transform.translation.x += vel.0.x * dt;
        transform.translation.y += vel.0.y * dt;
    }
}
