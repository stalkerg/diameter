use bevy::prelude::*;

use crate::level::scripting::ScriptingEngine;
use crate::state::{AppState, PauseKind, PauseState};

#[derive(Resource, Default)]
pub struct DialogBox {
    pub visible: bool,
    pub text: String,
    pub portrait: Option<Handle<Image>>,
    pub show_ok: bool,
    pub show_next: bool,
    pub show_prev: bool,
    pub on_ok: Option<String>,
    pub on_next: Option<String>,
    pub on_prev: Option<String>,
}

#[derive(Component)]
pub struct DialogRoot;

#[derive(Component)]
pub struct DialogText;

#[derive(Component)]
pub struct DialogPortrait;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogButton {
    Ok,
    Next,
    Prev,
}

pub fn setup_dialog(mut commands: Commands, asset_server: Res<AssetServer>) {
    let portrait_placeholder = asset_server.load("textures/gui/portraits/lucas.png");

    commands
        .spawn((
            DialogRoot,
            DespawnOnExit(AppState::InGame),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(600.0),
                        height: Val::Px(200.0),
                        padding: UiRect::all(Val::Px(15.0)),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(15.0),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.15, 0.95)),
                ))
                .with_children(|dialog| {
                    dialog.spawn((
                        DialogPortrait,
                        ImageNode::new(portrait_placeholder),
                        Node {
                            width: Val::Px(128.0),
                            height: Val::Px(128.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.1, 0.1, 0.2, 1.0)),
                        Visibility::Hidden,
                    ));

                    dialog
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            flex_grow: 1.0,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|right_side| {
                            right_side.spawn((
                                DialogText,
                                Text::new(""),
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.9, 0.9, 1.0)),
                            ));

                            right_side
                                .spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(10.0),
                                    justify_content: JustifyContent::End,
                                    ..default()
                                })
                                .with_children(|buttons| {
                                    spawn_dialog_button(buttons, "< Prev", DialogButton::Prev);
                                    spawn_dialog_button(buttons, "Next >", DialogButton::Next);
                                    spawn_dialog_button(buttons, "OK", DialogButton::Ok);
                                });
                        });
                });
        });
}

fn spawn_dialog_button(parent: &mut ChildSpawnerCommands, text: &str, button: DialogButton) {
    parent
        .spawn((
            button,
            Button,
            Node {
                padding: UiRect::axes(Val::Px(15.0), Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.2, 0.2, 0.4, 0.8)),
        ))
        .with_child((
            Text::new(text),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(Color::srgb(0.8, 0.8, 1.0)),
        ));
}

pub fn update_dialog_visibility(
    dialog_box: Res<DialogBox>,
    mut dialog_root: Query<
        &mut Visibility,
        (With<DialogRoot>, Without<DialogPortrait>, Without<Button>),
    >,
    mut dialog_text: Query<&mut Text, With<DialogText>>,
    mut portrait_query: Query<
        (&mut ImageNode, &mut Visibility),
        (With<DialogPortrait>, Without<DialogRoot>, Without<Button>),
    >,
    mut button_query: Query<
        (&DialogButton, &mut Visibility),
        (With<Button>, Without<DialogRoot>, Without<DialogPortrait>),
    >,
) {
    let Ok(mut visibility) = dialog_root.single_mut() else {
        return;
    };

    if dialog_box.visible {
        *visibility = Visibility::Visible;
        if let Ok(mut text) = dialog_text.single_mut() {
            **text = dialog_box.text.clone();
        }

        if let Ok((mut portrait, mut portrait_visibility)) = portrait_query.single_mut() {
            if let Some(handle) = dialog_box.portrait.clone() {
                portrait.image = handle;
                *portrait_visibility = Visibility::Visible;
            } else {
                *portrait_visibility = Visibility::Hidden;
            }
        }

        for (button, mut button_visibility) in &mut button_query {
            *button_visibility = match button {
                DialogButton::Ok if dialog_box.show_ok => Visibility::Visible,
                DialogButton::Next if dialog_box.show_next => Visibility::Visible,
                DialogButton::Prev if dialog_box.show_prev => Visibility::Visible,
                _ => Visibility::Hidden,
            };
        }
    } else {
        *visibility = Visibility::Hidden;

        if let Ok((_, mut portrait_visibility)) = portrait_query.single_mut() {
            *portrait_visibility = Visibility::Hidden;
        }

        for (_, mut button_visibility) in &mut button_query {
            *button_visibility = Visibility::Hidden;
        }
    }
}

pub fn handle_dialog_buttons(
    mut interaction_query: Query<
        (&Interaction, &DialogButton, &mut BackgroundColor),
        Changed<Interaction>,
    >,
    mut scripting: ResMut<ScriptingEngine>,
    mut dialog_box: ResMut<DialogBox>,
    mut pause_state: ResMut<PauseState>,
) {
    for (interaction, button, mut bg) in &mut interaction_query {
        match interaction {
            Interaction::Pressed => {
                let callback = match button {
                    DialogButton::Ok => dialog_box.on_ok.clone(),
                    DialogButton::Next => dialog_box.on_next.clone(),
                    DialogButton::Prev => dialog_box.on_prev.clone(),
                };

                if let Some(script_ref) = callback.filter(|path| !path.trim().is_empty()) {
                    scripting.schedule_next_script(script_ref);
                } else {
                    dialog_box.visible = false;
                    dialog_box.portrait = None;
                    dialog_box.on_ok = None;
                    dialog_box.on_next = None;
                    dialog_box.on_prev = None;
                    dialog_box.show_ok = false;
                    dialog_box.show_next = false;
                    dialog_box.show_prev = false;

                    if pause_state.kind == PauseKind::Dialog {
                        pause_state.kind = PauseKind::None;
                    }
                }
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgba(0.3, 0.3, 0.5, 0.9));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgba(0.2, 0.2, 0.4, 0.8));
            }
        }
    }
}
