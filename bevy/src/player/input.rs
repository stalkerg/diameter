use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::combat::weapon::Firing;
use crate::movement::body::*;
use crate::player::Player;
use crate::state::{PauseKind, PauseState};
use crate::ui::options::GameSettings;

pub fn player_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Thrust, &mut Heading, &mut Strafe, &mut Firing), With<Player>>,
    mut pause_state: ResMut<PauseState>,
    time: Res<Time>,
) {
    let Ok((mut thrust, mut heading, mut strafe, mut firing)) = query.single_mut() else {
        return;
    };

    // Thrust: W / Arrow Up
    thrust.power = if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        1.0
    } else {
        0.0
    };

    // Keyboard rotation: A/Left, D/Right
    // Uses actual delta time (original C++ uses reltime)
    let dt = time.delta_secs();
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        heading.target_angle += heading.turn_speed * dt;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        heading.target_angle -= heading.turn_speed * dt;
    }

    // Strafe: Q (left), E (right)
    strafe.0 = if keyboard.pressed(KeyCode::KeyQ) {
        1.0
    } else if keyboard.pressed(KeyCode::KeyE) {
        -1.0
    } else {
        0.0
    };

    // Fire: Ctrl (matches original C++) or Space (convenience)
    firing.0 = keyboard.pressed(KeyCode::ControlLeft)
        || keyboard.pressed(KeyCode::ControlRight)
        || keyboard.pressed(KeyCode::Space);

    // Pause
    if keyboard.just_pressed(KeyCode::Escape) {
        pause_state.kind = PauseKind::Menu;
    }
}

pub fn player_mouse_input(
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<crate::camera::FollowCamera>>,
    mut player_query: Query<(&Transform, &mut Heading, &mut Thrust, &mut Firing), With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    settings: Res<GameSettings>,
) {
    if !settings.mouse_input {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((camera, camera_global)) = camera_query.single() else {
        return;
    };
    let Ok((player_transform, mut heading, mut thrust, mut firing)) = player_query.single_mut()
    else {
        return;
    };

    // In original C++, SetToRot is only called on SDL_MOUSEMOTION events.
    // Keyboard A/D also modify to_rotation, so they must not be overwritten
    // by mouse every frame. Only apply mouse aiming when keyboard rotation
    // keys are NOT pressed.
    let keyboard_rotating = keyboard.pressed(KeyCode::KeyA)
        || keyboard.pressed(KeyCode::KeyD)
        || keyboard.pressed(KeyCode::ArrowLeft)
        || keyboard.pressed(KeyCode::ArrowRight);

    if let Some(cursor_pos) = window.cursor_position() {
        // Calculate normalized distance from screen center (0..1) for thrust
        let center = Vec2::new(window.width() / 2.0, window.height() / 2.0);
        let normalized = (cursor_pos - center) / center;
        let distance = normalized.length().min(1.0);

        // Mouse aiming: only when not using keyboard rotation
        if !keyboard_rotating {
            if let Ok(ray) = camera.viewport_to_world(camera_global, cursor_pos) {
                // Intersect ray with z=0 plane
                let t = -ray.origin.z / ray.direction.z;
                let world_pos = ray.origin + ray.direction * t;
                let delta = world_pos.truncate() - player_transform.translation.truncate();
                if delta.length() > 0.5 {
                    heading.target_angle = delta.y.atan2(delta.x);
                }
            }
        }

        // Right mouse button: thrust proportional to cursor distance from center
        // Use max() to not override keyboard thrust (W = 1.0)
        if mouse_button.pressed(MouseButton::Right) {
            thrust.power = thrust.power.max(distance);
        }
    }

    // Left mouse button: fire
    if mouse_button.pressed(MouseButton::Left) {
        firing.0 = true;
    }
}

pub fn player_weapon_switch(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut crate::combat::weapon::Weapon, With<Player>>,
) {
    let Ok(mut weapon) = query.single_mut() else {
        return;
    };

    if keyboard.just_pressed(KeyCode::Digit1) {
        weapon.kind = crate::combat::weapon::WeaponKind::Plasma;
        weapon.cooldown = Timer::from_seconds(weapon.kind.cooldown(), TimerMode::Once);
    }
    if keyboard.just_pressed(KeyCode::Digit2) {
        weapon.kind = crate::combat::weapon::WeaponKind::Laser;
        weapon.cooldown = Timer::from_seconds(weapon.kind.cooldown(), TimerMode::Once);
    }
    if keyboard.just_pressed(KeyCode::Digit3) {
        weapon.kind = crate::combat::weapon::WeaponKind::Rocket;
        weapon.cooldown = Timer::from_seconds(weapon.kind.cooldown(), TimerMode::Once);
    }
}
