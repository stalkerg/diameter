use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::player::Player;
use crate::state::gameplay_running;

#[derive(Component)]
pub struct FollowCamera;

#[derive(Component)]
pub struct BackgroundCamera;

pub const NEBULA_RENDER_LAYER: usize = 1;
pub const STAR_RENDER_LAYER: usize = 2;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(Update, follow_player.run_if(gameplay_running));
    }
}

fn setup_camera(mut commands: Commands) {
    let transform = camera_transform(Vec3::ZERO);

    // Render order intentionally mirrors the old OpenGL renderer:
    // 1) background decoration, 2) stars, 3) gameplay/world.
    // Keeping these in separate cameras avoids Bevy's transparent mesh sorting
    // placing a huge nebula quad over stars or additive engine flames.
    commands.spawn((
        BackgroundCamera,
        Camera3d::default(),
        Camera {
            order: 0,
            ..default()
        },
        camera_projection(),
        transform,
        RenderLayers::layer(NEBULA_RENDER_LAYER),
    ));

    commands.spawn((
        BackgroundCamera,
        Camera3d::default(),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        camera_projection(),
        transform,
        RenderLayers::layer(STAR_RENDER_LAYER),
    ));

    commands.spawn((
        FollowCamera,
        Camera3d::default(),
        Camera {
            order: 2,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        camera_projection(),
        transform,
        RenderLayers::layer(0),
    ));
}

fn camera_projection() -> Projection {
    Projection::Perspective(PerspectiveProjection {
        fov: 60.0_f32.to_radians(),
        ..default()
    })
}

fn camera_transform(target: Vec3) -> Transform {
    let tilt_offset = -4.0;
    Transform::from_xyz(target.x, target.y + tilt_offset, 18.0)
        .looking_at(Vec3::new(target.x, target.y, 0.0), Vec3::Y)
}

fn follow_player(
    player_query: Query<
        &Transform,
        (
            With<Player>,
            Without<FollowCamera>,
            Without<BackgroundCamera>,
        ),
    >,
    mut main_camera: Query<&mut Transform, With<FollowCamera>>,
    mut background_cameras: Query<&mut Transform, (With<BackgroundCamera>, Without<FollowCamera>)>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let transform = camera_transform(player_transform.translation);

    if let Ok(mut camera_transform) = main_camera.single_mut() {
        *camera_transform = transform;
    }

    for mut background_transform in &mut background_cameras {
        *background_transform = transform;
    }
}
