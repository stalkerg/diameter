use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

use crate::state::AppState;

#[derive(Resource)]
pub struct GameSettings {
    pub fullscreen: bool,
    pub mouse_input: bool,
    pub sound_enabled: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            mouse_input: true,
            sound_enabled: true,
        }
    }
}

#[derive(Component)]
struct OptionsRoot;

#[derive(Component)]
pub(crate) enum OptionsButton {
    Apply,
    Return,
}

#[derive(Component)]
pub(crate) struct ButtonImages {
    normal: Handle<Image>,
    hovered: Handle<Image>,
}

#[derive(Component)]
pub(crate) enum SettingCheckbox {
    Fullscreen,
    MouseInput,
    Sound,
}

#[derive(Component)]
pub(crate) struct CheckboxMarker;

pub(crate) fn setup_options(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    settings: Res<GameSettings>,
) {
    let font = asset_server.load("fonts/Oxanium.ttf");

    commands
        .spawn((
            OptionsRoot,
            DespawnOnExit(AppState::Options),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(15.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.08, 1.0)),
        ))
        .with_children(|parent| {
            // Hint text at top (like original: "Settings will be applied after
            // the game is restarted.")
            parent.spawn((
                Text::new("Settings will be applied after\nthe game is restarted."),
                TextFont {
                    font: font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.8, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            // Settings rows — two-column layout: label left, checkbox right
            spawn_option_row(
                parent,
                &font,
                "Fullscreen:",
                SettingCheckbox::Fullscreen,
                settings.fullscreen,
            );
            spawn_option_row(
                parent,
                &font,
                "Mouse:",
                SettingCheckbox::MouseInput,
                settings.mouse_input,
            );
            spawn_option_row(
                parent,
                &font,
                "Music:",
                SettingCheckbox::Sound,
                settings.sound_enabled,
            );

            // Bottom buttons row: Return + Apply side by side
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(30.0),
                    margin: UiRect::top(Val::Px(40.0)),
                    ..default()
                })
                .with_children(|row| {
                    // Return button (image-based)
                    let normal = asset_server.load("textures/gui/menu/return.png");
                    let hovered = asset_server.load("textures/gui/menu/return-.png");

                    row.spawn((
                        OptionsButton::Return,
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

                    // Apply button (text-based)
                    row.spawn((
                        OptionsButton::Apply,
                        Button,
                        Node {
                            width: Val::Px(200.0),
                            height: Val::Px(40.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.15, 0.15, 0.3)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Apply"),
                            TextFont {
                                font: font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.9, 0.9, 1.0)),
                        ));
                    });
                });
        });
}

fn spawn_option_row(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    checkbox: SettingCheckbox,
    checked: bool,
) {
    parent
        .spawn((
            checkbox,
            Button,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                width: Val::Px(450.0),
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(5.0)),
                margin: UiRect::bottom(Val::Px(10.0)),
                ..default()
            },
        ))
        .with_children(|row| {
            // Label on the left
            row.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font: font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.8, 1.0)),
            ));

            // Checkbox on the right
            row.spawn((
                CheckboxMarker,
                Node {
                    width: Val::Px(28.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                BackgroundColor(if checked {
                    Color::srgb(0.3, 0.6, 0.3)
                } else {
                    Color::srgb(0.2, 0.2, 0.3)
                }),
            ));
        });
}

pub(crate) fn handle_options_checkboxes(
    mut interaction_query: Query<
        (&Interaction, &SettingCheckbox, &Children),
        (Changed<Interaction>, With<Button>),
    >,
    mut checkbox_query: Query<&mut BackgroundColor, With<CheckboxMarker>>,
    mut settings: ResMut<GameSettings>,
) {
    for (interaction, checkbox, children) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            let value = match checkbox {
                SettingCheckbox::Fullscreen => {
                    settings.fullscreen = !settings.fullscreen;
                    settings.fullscreen
                }
                SettingCheckbox::MouseInput => {
                    settings.mouse_input = !settings.mouse_input;
                    settings.mouse_input
                }
                SettingCheckbox::Sound => {
                    settings.sound_enabled = !settings.sound_enabled;
                    settings.sound_enabled
                }
            };

            // Update checkbox visual
            for child in children.iter() {
                if let Ok(mut bg) = checkbox_query.get_mut(child) {
                    *bg = if value {
                        BackgroundColor(Color::srgb(0.3, 0.6, 0.3))
                    } else {
                        BackgroundColor(Color::srgb(0.2, 0.2, 0.3))
                    };
                }
            }
        }
    }
}

pub(crate) fn handle_options_buttons(
    mut interaction_query: Query<
        (
            &Interaction,
            &OptionsButton,
            Option<&ButtonImages>,
            Option<&mut ImageNode>,
            Option<&mut BackgroundColor>,
        ),
        (
            Changed<Interaction>,
            Without<SettingCheckbox>,
            Without<CheckboxMarker>,
        ),
    >,
    mut next_state: ResMut<NextState<AppState>>,
    settings: Res<GameSettings>,
    mut global_volume: ResMut<GlobalVolume>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    for (interaction, button, images, image_node, bg_color) in &mut interaction_query {
        match interaction {
            Interaction::Pressed => match button {
                OptionsButton::Apply => {
                    // Sound toggle
                    global_volume.volume = if settings.sound_enabled {
                        bevy::audio::Volume::Linear(1.0)
                    } else {
                        bevy::audio::Volume::Linear(0.0)
                    };

                    // Fullscreen toggle
                    if let Ok(mut window) = windows.single_mut() {
                        window.mode = if settings.fullscreen {
                            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
                        } else {
                            WindowMode::Windowed
                        };
                    }
                }
                OptionsButton::Return => {
                    next_state.set(AppState::MainMenu);
                }
            },
            Interaction::Hovered => {
                if let (Some(imgs), Some(mut img)) = (images, image_node) {
                    img.image = imgs.hovered.clone();
                } else if let Some(mut bg) = bg_color {
                    *bg = BackgroundColor(Color::srgb(0.25, 0.25, 0.45));
                }
            }
            Interaction::None => {
                if let (Some(imgs), Some(mut img)) = (images, image_node) {
                    img.image = imgs.normal.clone();
                } else if let Some(mut bg) = bg_color {
                    *bg = BackgroundColor(Color::srgb(0.15, 0.15, 0.3));
                }
            }
        }
    }
}
