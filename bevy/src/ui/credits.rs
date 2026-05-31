use bevy::prelude::*;

use crate::state::AppState;

#[derive(Component)]
struct CreditsRoot;

#[derive(Component)]
pub(crate) struct ReturnButton;

#[derive(Component)]
pub(crate) struct ButtonImages {
    normal: Handle<Image>,
    hovered: Handle<Image>,
}

pub(crate) fn setup_credits(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Oxanium.ttf");

    commands
        .spawn((
            CreditsRoot,
            DespawnOnExit(AppState::Credits),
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
            // Credits text container — left-aligned like original
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Start,
                    row_gap: Val::Px(12.0),
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                })
                .with_children(|col| {
                    let credits = [
                        ("Idea:", "stalkerg, Ranger"),
                        ("Programming:", "stalkerg"),
                        ("3D Modeling:", "Genma"),
                        ("Art:", "Ranger, stalkerg, evil-bc"),
                        ("Music:", "stalkerg"),
                    ];

                    for (role, names) in credits {
                        col.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new(role.to_string()),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.9, 0.75, 0.3)),
                            ));
                            row.spawn((
                                Text::new(names.to_string()),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.7, 0.8, 1.0)),
                            ));
                        });
                    }
                });

            // Return button — centered
            let normal = asset_server.load("textures/gui/menu/return.png");
            let hovered = asset_server.load("textures/gui/menu/return-.png");

            parent.spawn((
                ReturnButton,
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
        });
}

pub(crate) fn handle_credits_buttons(
    mut interaction_query: Query<
        (&Interaction, &ButtonImages, &mut ImageNode),
        (Changed<Interaction>, With<ReturnButton>),
    >,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, images, mut image_node) in &mut interaction_query {
        match interaction {
            Interaction::Pressed => {
                next_state.set(AppState::MainMenu);
            }
            Interaction::Hovered => {
                image_node.image = images.hovered.clone();
            }
            Interaction::None => {
                image_node.image = images.normal.clone();
            }
        }
    }
}
