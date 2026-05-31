use bevy::prelude::*;

use crate::ai::behavior::AiBrain;
use crate::combat::weapon::Weapon;
use crate::player::Player;
use crate::ship::bundle::Faction;
use crate::ship::stats::*;
use crate::state::AppState;

#[derive(Component)]
pub struct HudRoot;

#[derive(Component, Default)]
pub struct HpBar;

#[derive(Component, Default)]
pub struct ShieldBar;

#[derive(Component, Default)]
pub struct EnergyBar;

#[derive(Component)]
pub struct FragCounter;

#[derive(Component)]
pub struct WeaponIndicator;

#[derive(Component)]
pub struct RadarRoot;

#[derive(Component)]
pub struct RadarDot;

pub fn setup_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            DespawnOnExit(AppState::InGame),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .with_children(|parent| {
            // Left panel: HP/Shield/Energy bars
            parent
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10.0),
                    bottom: Val::Px(10.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|panel| {
                    spawn_bar::<HpBar>(panel, "HP", Color::srgb(0.8, 0.2, 0.2));
                    spawn_bar::<ShieldBar>(panel, "SH", Color::srgb(0.2, 0.5, 1.0));
                    spawn_bar::<EnergyBar>(panel, "EN", Color::srgb(0.2, 0.8, 0.3));
                });

            // Top-right: frag counter and weapon indicator
            parent
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(10.0),
                    top: Val::Px(10.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn((
                        FragCounter,
                        Text::new("Kills: 0"),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    ));
                    panel.spawn((
                        WeaponIndicator,
                        Text::new("Weapon: Plasma"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.7, 0.7, 1.0)),
                    ));
                });

            // Bottom-right: Radar
            parent.spawn((
                RadarRoot,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(10.0),
                    bottom: Val::Px(10.0),
                    width: Val::Px(150.0),
                    height: Val::Px(150.0),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.1, 0.2, 0.5)),
            ));
        });
}

fn spawn_bar<M: Component + Default>(parent: &mut ChildSpawnerCommands, label: &str, color: Color) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            ));

            // Bar background
            row.spawn((
                Node {
                    width: Val::Px(150.0),
                    height: Val::Px(12.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
            ))
            .with_child((
                M::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}

pub fn update_hud(
    player_query: Query<(&HitPoints, &Shield, &Energy, &Player, &Weapon), With<Player>>,
    mut hp_bar: Query<&mut Node, (With<HpBar>, Without<ShieldBar>, Without<EnergyBar>)>,
    mut shield_bar: Query<&mut Node, (With<ShieldBar>, Without<HpBar>, Without<EnergyBar>)>,
    mut energy_bar: Query<&mut Node, (With<EnergyBar>, Without<HpBar>, Without<ShieldBar>)>,
    mut frag_text: Query<&mut Text, (With<FragCounter>, Without<WeaponIndicator>)>,
    mut weapon_text: Query<&mut Text, (With<WeaponIndicator>, Without<FragCounter>)>,
) {
    let Ok((hp, shield, energy, player, weapon)) = player_query.single() else {
        return;
    };

    if let Ok(mut node) = hp_bar.single_mut() {
        node.width = Val::Percent((hp.current / hp.max * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut node) = shield_bar.single_mut() {
        node.width = Val::Percent((shield.current / shield.max * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut node) = energy_bar.single_mut() {
        node.width = Val::Percent((energy.current / energy.max * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut text) = frag_text.single_mut() {
        **text = format!("Kills: {}", player.kills);
    }
    if let Ok(mut text) = weapon_text.single_mut() {
        **text = format!("Weapon: {:?}", weapon.kind);
    }
}

pub fn update_radar(
    mut commands: Commands,
    radar_root: Query<Entity, With<RadarRoot>>,
    player_query: Query<&Transform, With<Player>>,
    contacts: Query<(&Transform, &Faction), (Or<(With<Player>, With<AiBrain>)>, Without<Player>)>,
    existing_dots: Query<Entity, With<RadarDot>>,
) {
    let Ok(radar_entity) = radar_root.single() else {
        return;
    };
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    for dot in &existing_dots {
        commands.entity(dot).despawn();
    }

    let player_pos = player_transform.translation.truncate();
    let radar_scale = 150.0 / 60.0;

    commands.entity(radar_entity).with_child((
        RadarDot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(72.0),
            top: Val::Px(72.0),
            width: Val::Px(6.0),
            height: Val::Px(6.0),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(Faction::Player.radar_color()),
    ));

    for (contact_transform, faction) in &contacts {
        let relative = contact_transform.translation.truncate() - player_pos;

        if relative.length() > 30.0 {
            continue;
        }

        let rx = 75.0 + relative.x * radar_scale;
        let ry = 75.0 - relative.y * radar_scale;

        if rx < 0.0 || rx > 150.0 || ry < 0.0 || ry > 150.0 {
            continue;
        }

        commands.entity(radar_entity).with_child((
            RadarDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(rx - 3.0),
                top: Val::Px(ry - 3.0),
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(faction.radar_color()),
        ));
    }
}
