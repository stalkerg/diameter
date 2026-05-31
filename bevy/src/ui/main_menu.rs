use bevy::prelude::*;

use crate::state::{AppState, PlayMode};

#[derive(Component)]
pub struct MainMenuRoot;

#[derive(Component)]
pub(crate) enum MenuButton {
    Arena,
    Mission,
    Options,
    Credits,
    Quit,
}

#[derive(Component)]
pub(crate) struct ButtonImages {
    normal: Handle<Image>,
    hovered: Handle<Image>,
}

pub(crate) fn setup_main_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            MainMenuRoot,
            DespawnOnExit(AppState::MainMenu),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.08, 1.0)),
        ))
        .with_children(|parent| {
            // Logo
            parent.spawn((
                ImageNode::new(asset_server.load("textures/gui/menu/logo.png")),
                Node {
                    width: Val::Px(400.0),
                    height: Val::Px(400.0),
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/start.png",
                "textures/gui/menu/start-.png",
                MenuButton::Arena,
            );
            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/new.png",
                "textures/gui/menu/new-.png",
                MenuButton::Mission,
            );
            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/options.png",
                "textures/gui/menu/options-.png",
                MenuButton::Options,
            );
            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/credits.png",
                "textures/gui/menu/credits-.png",
                MenuButton::Credits,
            );
            spawn_image_button(
                parent,
                &asset_server,
                "textures/gui/menu/quit.png",
                "textures/gui/menu/quit-.png",
                MenuButton::Quit,
            );
        });
}

fn spawn_image_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &Res<AssetServer>,
    normal_path: &'static str,
    hovered_path: &'static str,
    button: MenuButton,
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

pub(crate) fn handle_menu_buttons(
    mut interaction_query: Query<
        (&Interaction, &MenuButton, &ButtonImages, &mut ImageNode),
        Changed<Interaction>,
    >,
    mut next_state: ResMut<NextState<AppState>>,
    mut play_mode: ResMut<PlayMode>,
    mut exit: MessageWriter<AppExit>,
) {
    for (interaction, button, images, mut image_node) in &mut interaction_query {
        match interaction {
            Interaction::Pressed => match button {
                MenuButton::Arena => {
                    *play_mode = PlayMode::Arena;
                    next_state.set(AppState::InGame);
                }
                MenuButton::Mission => {
                    *play_mode = PlayMode::Mission;
                    next_state.set(AppState::InGame);
                }
                MenuButton::Options => {
                    next_state.set(AppState::Options);
                }
                MenuButton::Credits => {
                    next_state.set(AppState::Credits);
                }
                MenuButton::Quit => {
                    exit.write(AppExit::Success);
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
