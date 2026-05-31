use bevy::prelude::*;

use crate::state::{AppState, PauseKind, PauseState};

#[derive(Component)]
pub struct PauseMenuRoot;

#[derive(Component)]
pub(crate) enum PauseButton {
    Resume,
    MainMenu,
}

#[derive(Component)]
pub(crate) struct ButtonImages {
    normal: Handle<Image>,
    hovered: Handle<Image>,
}

pub(crate) fn setup_pause_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pause_state: Res<PauseState>,
) {
    let font = asset_server.load("fonts/Oxanium.ttf");

    commands
        .spawn((
            PauseMenuRoot,
            DespawnOnExit(AppState::InGame),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            if pause_state.kind == PauseKind::Menu {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("PAUSED"),
                TextFont {
                    font,
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/resume.png",
                "textures/gui/menu/resume-.png",
                PauseButton::Resume,
            );
            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/return.png",
                "textures/gui/menu/return-.png",
                PauseButton::MainMenu,
            );
        });
}

fn spawn_image_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &Res<AssetServer>,
    normal_path: &'static str,
    hovered_path: &'static str,
    button: PauseButton,
) {
    let normal = asset_server.load(normal_path);
    let hovered = asset_server.load(hovered_path);

    parent.spawn((
        button,
        Button,
        ButtonImages {
            normal: normal.clone(),
            hovered,
        },
        ImageNode::new(normal),
        Node {
            width: Val::Px(300.0),
            height: Val::Px(37.5),
            ..default()
        },
    ));
}

pub(crate) fn handle_pause_buttons(
    mut interaction_query: Query<
        (&Interaction, &PauseButton, &ButtonImages, &mut ImageNode),
        Changed<Interaction>,
    >,
    mut pause_state: ResMut<PauseState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, button, images, mut image_node) in &mut interaction_query {
        match interaction {
            Interaction::Pressed => match button {
                PauseButton::Resume => {
                    pause_state.kind = PauseKind::None;
                }
                PauseButton::MainMenu => {
                    pause_state.kind = PauseKind::None;
                    next_state.set(AppState::MainMenu);
                }
            },
            Interaction::Hovered => {
                image_node.image = images.hovered.clone();
            }
            Interaction::None => {
                image_node.image = images.normal.clone();
            }
        }
    }
}

pub(crate) fn sync_pause_menu_visibility(
    pause_state: Res<PauseState>,
    mut roots: Query<&mut Visibility, With<PauseMenuRoot>>,
) {
    for mut root_visibility in &mut roots {
        *root_visibility = if pause_state.kind == PauseKind::Menu {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
