use bevy::prelude::*;

use crate::camera::FollowCamera;
use crate::combat::damage::DeathEvent;
use crate::combat::weapon::ShotEvent;
use crate::state::AppState;

#[derive(Component)]
pub struct BackgroundMusic;

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), start_music)
            .add_systems(OnExit(AppState::InGame), stop_music)
            .add_systems(
                Update,
                (play_explosion_sfx, play_shot_sfx).run_if(in_state(AppState::InGame)),
            );
    }
}

fn start_music(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        BackgroundMusic,
        AudioPlayer::new(asset_server.load("audio/music/AmbDune.ogg")),
        PlaybackSettings::LOOP,
    ));
}

fn stop_music(mut commands: Commands, music: Query<Entity, With<BackgroundMusic>>) {
    for entity in &music {
        commands.entity(entity).despawn();
    }
}

fn play_explosion_sfx(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut death_events: MessageReader<DeathEvent>,
    camera: Query<&Transform, With<FollowCamera>>,
) {
    let Ok(cam_transform) = camera.single() else {
        return;
    };

    for event in death_events.read() {
        let dist = cam_transform
            .translation
            .truncate()
            .distance(event.position.truncate());
        let volume = (1.0 - dist / 32.0).clamp(0.0, 1.0);

        if volume > 0.01 {
            commands.spawn((
                AudioPlayer::new(asset_server.load("audio/sfx/explode.ogg")),
                PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(volume)),
            ));
        }
    }
}

fn play_shot_sfx(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut shot_events: MessageReader<ShotEvent>,
    camera: Query<&Transform, With<FollowCamera>>,
) {
    let Ok(cam_transform) = camera.single() else {
        return;
    };

    for event in shot_events.read() {
        let dist = cam_transform
            .translation
            .truncate()
            .distance(event.position.truncate());
        let volume = (1.0 - dist / 32.0).clamp(0.0, 1.0);

        if volume > 0.01 {
            commands.spawn((
                AudioPlayer::new(asset_server.load("audio/sfx/shot.ogg")),
                PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(volume)),
            ));
        }
    }
}
