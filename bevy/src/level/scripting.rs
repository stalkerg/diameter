use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use rhai::{AST, Engine};

use crate::ai::behavior::{AiBrain, AiTask};
use crate::combat::weapon::{Firing, Weapon, WeaponKind};
use crate::movement::body::*;
use crate::player::Player;
use crate::ship::bundle::*;
use crate::ship::stats::*;
use crate::state::{AppState, PauseKind, PauseState};
use crate::ui::dialog::DialogBox;

fn parse_ship_kind(kind: &str) -> ShipKind {
    match kind.trim().to_ascii_lowercase().as_str() {
        "ship1" | "interceptor" | "dragonfly" => ShipKind::Interceptor,
        "ship2" | "gunship" | "blackwar" => ShipKind::Gunship,
        "ship4" | "freighter" | "transport" | "darkbomb" => ShipKind::Freighter,
        "ship3" | "fighter" | "playership" | "player" => ShipKind::Fighter,
        _ => ShipKind::Fighter,
    }
}

fn parse_weapon_kind(kind: &str) -> WeaponKind {
    match kind.trim().to_ascii_lowercase().as_str() {
        "laser" | "liser" | "2" => WeaponKind::Laser,
        "rocket" | "3" => WeaponKind::Rocket,
        _ => WeaponKind::Plasma,
    }
}

fn parse_faction(kind: &str) -> Faction {
    Faction::parse(kind)
}

fn weapon_kind_id(kind: WeaponKind) -> i64 {
    match kind {
        WeaponKind::Plasma => 1,
        WeaponKind::Laser => 2,
        WeaponKind::Rocket => 3,
    }
}

fn weapon_kind_name(kind: WeaponKind) -> &'static str {
    match kind {
        WeaponKind::Plasma => "Plasma",
        WeaponKind::Laser => "Laser",
        WeaponKind::Rocket => "Rocket",
    }
}

fn faction_name(kind: Faction) -> &'static str {
    kind.as_str()
}

#[derive(Clone)]
struct ScriptEntitySnapshot {
    position: Vec2,
    hp: Option<(f32, f32)>,
    shield: Option<(f32, f32)>,
    energy: Option<(f32, f32)>,
    weapon: Option<WeaponKind>,
    kills: Option<u32>,
    faction: Faction,
}

#[derive(Clone, Default)]
struct ScriptWorldSnapshot {
    entities: std::collections::HashMap<String, ScriptEntitySnapshot>,
}

impl ScriptWorldSnapshot {
    fn capture(
        named_entities: &Query<(
            &Name,
            &Transform,
            Option<&HitPoints>,
            Option<&Shield>,
            Option<&Energy>,
            Option<&Weapon>,
            Option<&Faction>,
            Option<&Player>,
            Option<&AiBrain>,
        )>,
    ) -> Self {
        let mut entities = std::collections::HashMap::new();
        for (name, transform, hp, shield, energy, weapon, faction, player, ai) in named_entities {
            entities.insert(
                name.as_str().to_string(),
                ScriptEntitySnapshot {
                    position: transform.translation.truncate(),
                    hp: hp.map(|value| (value.current, value.max)),
                    shield: shield.map(|value| (value.current, value.max)),
                    energy: energy.map(|value| (value.current, value.max)),
                    weapon: weapon.map(|value| value.kind),
                    kills: player
                        .map(|value| value.kills)
                        .or_else(|| ai.map(|value| value.kills)),
                    faction: faction.copied().unwrap_or(Faction::Neutral),
                },
            );
        }
        Self { entities }
    }

    fn entity(&self, name: &str) -> Option<&ScriptEntitySnapshot> {
        self.entities.get(name)
    }

    fn position_of(&self, name: &str) -> Option<Vec2> {
        self.entity(name).map(|entity| entity.position)
    }

    fn hp_current(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.hp.map(|(current, _)| current))
    }

    fn hp_max(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.hp.map(|(_, max)| max))
    }

    fn shield_current(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.shield.map(|(current, _)| current))
    }

    fn shield_max(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.shield.map(|(_, max)| max))
    }

    fn energy_current(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.energy.map(|(current, _)| current))
    }

    fn energy_max(&self, name: &str) -> Option<f32> {
        self.entity(name)
            .and_then(|entity| entity.energy.map(|(_, max)| max))
    }

    fn weapon(&self, name: &str) -> Option<WeaponKind> {
        self.entity(name).and_then(|entity| entity.weapon)
    }

    fn kills(&self, name: &str) -> Option<u32> {
        self.entity(name).and_then(|entity| entity.kills)
    }

    fn faction(&self, name: &str) -> Option<Faction> {
        self.entity(name).map(|entity| entity.faction)
    }

    fn count_matching(&self, prefix: Option<&str>, faction: Option<Faction>) -> usize {
        self.entities
            .iter()
            .filter(|(name, entity)| {
                prefix.is_none_or(|prefix| name.starts_with(prefix))
                    && faction.is_none_or(|faction| entity.faction == faction)
            })
            .count()
    }

    fn nearest_matching(
        &self,
        origin: &str,
        prefix: Option<&str>,
        faction: Option<Faction>,
    ) -> Option<String> {
        let origin_pos = self.position_of(origin)?;
        let mut best: Option<(&str, f32)> = None;

        for (name, entity) in &self.entities {
            if name == origin {
                continue;
            }
            if prefix.is_some_and(|prefix| !name.starts_with(prefix)) {
                continue;
            }
            if faction.is_some_and(|faction| entity.faction != faction) {
                continue;
            }

            let dist = origin_pos.distance(entity.position);
            match best {
                None => best = Some((name.as_str(), dist)),
                Some((best_name, best_dist))
                    if dist < best_dist
                        || ((dist - best_dist).abs() <= f32::EPSILON
                            && name.as_str() < best_name) =>
                {
                    best = Some((name.as_str(), dist));
                }
                _ => {}
            }
        }

        best.map(|(name, _)| name.to_string())
    }

    fn nearest_hostile_to(&self, origin: &str) -> Option<String> {
        let origin_faction = self.faction(origin)?;
        let origin_pos = self.position_of(origin)?;
        let mut best: Option<(&str, f32)> = None;

        for (name, entity) in &self.entities {
            if name == origin || !origin_faction.is_hostile_to(entity.faction) {
                continue;
            }

            let dist = origin_pos.distance(entity.position);
            match best {
                None => best = Some((name.as_str(), dist)),
                Some((best_name, best_dist))
                    if dist < best_dist
                        || ((dist - best_dist).abs() <= f32::EPSILON
                            && name.as_str() < best_name) =>
                {
                    best = Some((name.as_str(), dist));
                }
                _ => {}
            }
        }

        best.map(|(name, _)| name.to_string())
    }
}

#[derive(Debug, Clone)]
pub enum ScriptCommand {
    Pause(f64),
    NextScript(String),
    NewShip {
        id: i64,
        kind: String,
    },
    SetShipKind {
        ship_id: i64,
        kind: String,
    },
    SetFaction {
        ship_id: i64,
        faction: String,
    },
    SetName {
        ship_id: i64,
        name: String,
    },
    SetPosition {
        ship_id: i64,
        x: f64,
        y: f64,
    },
    SetHealth {
        ship_id: i64,
        hp: f64,
        max_hp: f64,
    },
    SetShield {
        ship_id: i64,
        shield: f64,
        max_shield: f64,
        regen: f64,
    },
    SetEnergy {
        ship_id: i64,
        energy: f64,
        max_energy: f64,
        regen: f64,
    },
    SetMovement {
        ship_id: i64,
        force: f64,
        mass: f64,
        turn_speed: f64,
    },
    SetWeapon {
        ship_id: i64,
        kind: String,
    },
    SpawnShip {
        ship_id: i64,
    },
    OrderAttack {
        ship_name: String,
        target_name: String,
    },
    OrderFollow {
        ship_name: String,
        target_name: String,
    },
    ShowDialog {
        text: String,
        portrait: String,
        has_ok: bool,
        has_next: bool,
        has_prev: bool,
        on_ok: Option<String>,
        on_next: Option<String>,
        on_prev: Option<String>,
    },
    HideDialog,
    SetPaused(bool),
    GoToMenu,
}

#[derive(Resource)]
pub struct ScriptingEngine {
    #[allow(dead_code)]
    pub engine: Engine,
    #[allow(dead_code)]
    pub current_ast: Option<AST>,
    pub commands: VecDeque<ScriptCommand>,
    pub pause_timer: Option<Timer>,
    pub next_script: Option<String>,
    pub pending_ships: std::collections::HashMap<i64, PendingShip>,
    pub next_ship_id: i64,
}

pub struct PendingShip {
    pub kind: ShipKind,
    pub faction: Faction,
    pub name: String,
    pub position: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub shield: f32,
    pub max_shield: f32,
    pub shield_regen: f32,
    pub energy: f32,
    pub max_energy: f32,
    pub energy_regen: f32,
    pub max_force: f32,
    pub mass: f32,
    pub turn_speed: f32,
    pub weapon: WeaponKind,
}

impl Default for PendingShip {
    fn default() -> Self {
        let config = ShipKind::Fighter.base_stats();
        Self {
            kind: ShipKind::Fighter,
            faction: Faction::Enemy,
            name: "Ship".to_string(),
            position: Vec2::ZERO,
            hp: config.hp,
            max_hp: config.hp,
            shield: config.shield,
            max_shield: config.shield,
            shield_regen: config.shield_regen,
            energy: config.energy,
            max_energy: config.energy,
            energy_regen: config.energy_regen,
            max_force: config.max_force,
            mass: config.mass,
            turn_speed: config.turn_speed,
            weapon: WeaponKind::Plasma,
        }
    }
}

impl Default for ScriptingEngine {
    fn default() -> Self {
        let engine = Engine::new();
        Self {
            engine,
            current_ast: None,
            commands: VecDeque::new(),
            pause_timer: None,
            next_script: None,
            pending_ships: std::collections::HashMap::new(),
            next_ship_id: 1,
        }
    }
}

impl ScriptingEngine {
    pub fn schedule_next_script(&mut self, script_ref: impl Into<String>) {
        let script_ref = script_ref.into();
        if !script_ref.trim().is_empty() {
            self.next_script = Some(script_ref);
        }
    }

    fn resolve_script_source(script_ref: &str) -> Option<String> {
        let script_ref = script_ref.trim();
        if script_ref.is_empty() {
            return None;
        }

        if let Some(inline) = script_ref.strip_prefix("inline:") {
            return Some(inline.to_string());
        }

        if script_ref.ends_with(".py") {
            eprintln!(
                "Legacy Python script '{}' cannot be executed by the Rhai scripting engine yet.",
                script_ref
            );
            return None;
        }

        let candidates = [
            PathBuf::from(script_ref),
            Path::new(env!("CARGO_MANIFEST_DIR")).join(script_ref),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(script_ref),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/scripts")
                .join(script_ref),
        ];

        for candidate in candidates {
            if candidate.is_file() {
                match fs::read_to_string(&candidate) {
                    Ok(source) => return Some(source),
                    Err(err) => {
                        eprintln!("Failed to read script '{}': {}", candidate.display(), err);
                        return None;
                    }
                }
            }
        }

        eprintln!(
            "Script '{}' was scheduled, but no Rhai source file was found.",
            script_ref
        );
        None
    }

    fn run_scheduled_script(&mut self, world: &ScriptWorldSnapshot) -> bool {
        let Some(script_ref) = self.next_script.take() else {
            return false;
        };

        let Some(source) = Self::resolve_script_source(&script_ref) else {
            return false;
        };

        self.run_script_with_world(&source, world.clone());
        true
    }

    #[allow(dead_code)]
    pub fn run_script(&mut self, script_text: &str) {
        self.run_script_with_world(script_text, ScriptWorldSnapshot::default());
    }

    fn run_script_with_world(&mut self, script_text: &str, world: ScriptWorldSnapshot) {
        let commands = std::sync::Arc::new(std::sync::Mutex::new(Vec::<ScriptCommand>::new()));

        let mut engine = Engine::new();

        // Register API functions
        let cmds = commands.clone();
        engine.register_fn("pause", move |ms: i64| {
            cmds.lock().unwrap().push(ScriptCommand::Pause(ms as f64));
        });

        let cmds = commands.clone();
        engine.register_fn("next_script", move |path: String| {
            cmds.lock().unwrap().push(ScriptCommand::NextScript(path));
        });

        let cmds = commands.clone();
        let next_id = std::sync::Arc::new(std::sync::Mutex::new(self.next_ship_id));
        let ship_id_counter = next_id.clone();
        engine.register_fn("new_ship", move || -> i64 {
            let mut id = ship_id_counter.lock().unwrap();
            let ship_id = *id;
            *id += 1;
            cmds.lock().unwrap().push(ScriptCommand::NewShip {
                id: ship_id,
                kind: "Ship3".to_string(),
            });
            ship_id
        });

        let name_counter = next_id.clone();
        engine.register_fn("unique_name", move |prefix: String| -> String {
            let mut id = name_counter.lock().unwrap();
            let value = *id;
            *id += 1;
            format!("{}_{}", prefix, value)
        });

        let cmds = commands.clone();
        engine.register_fn("set_ship_kind", move |ship_id: i64, kind: String| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetShipKind { ship_id, kind });
        });

        let cmds = commands.clone();
        engine.register_fn("set_faction", move |ship_id: i64, faction: String| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetFaction { ship_id, faction });
        });

        let cmds = commands.clone();
        engine.register_fn("set_team", move |ship_id: i64, faction: String| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetFaction { ship_id, faction });
        });

        let cmds = commands.clone();
        engine.register_fn("set_name", move |ship_id: i64, name: String| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetName { ship_id, name });
        });

        let cmds = commands.clone();
        engine.register_fn("set_position", move |ship_id: i64, x: f64, y: f64| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetPosition { ship_id, x, y });
        });

        let cmds = commands.clone();
        engine.register_fn("set_position", move |ship_id: i64, x: i64, y: i64| {
            cmds.lock().unwrap().push(ScriptCommand::SetPosition {
                ship_id,
                x: x as f64,
                y: y as f64,
            });
        });

        let cmds = commands.clone();
        engine.register_fn("set_health", move |ship_id: i64, hp: f64, max_hp: f64| {
            cmds.lock().unwrap().push(ScriptCommand::SetHealth {
                ship_id,
                hp,
                max_hp,
            });
        });

        let cmds = commands.clone();
        engine.register_fn(
            "set_shield",
            move |ship_id: i64, shield: f64, max_shield: f64, regen: f64| {
                cmds.lock().unwrap().push(ScriptCommand::SetShield {
                    ship_id,
                    shield,
                    max_shield,
                    regen,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn(
            "set_energy",
            move |ship_id: i64, energy: f64, max_energy: f64, regen: f64| {
                cmds.lock().unwrap().push(ScriptCommand::SetEnergy {
                    ship_id,
                    energy,
                    max_energy,
                    regen,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn(
            "set_movement",
            move |ship_id: i64, force: f64, mass: f64, turn_speed: f64| {
                cmds.lock().unwrap().push(ScriptCommand::SetMovement {
                    ship_id,
                    force,
                    mass,
                    turn_speed,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn("set_weapon", move |ship_id: i64, kind: String| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SetWeapon { ship_id, kind });
        });

        let cmds = commands.clone();
        engine.register_fn("spawn_ship", move |ship_id: i64| {
            cmds.lock()
                .unwrap()
                .push(ScriptCommand::SpawnShip { ship_id });
        });

        let cmds = commands.clone();
        engine.register_fn(
            "order_attack",
            move |ship_name: String, target_name: String| {
                cmds.lock().unwrap().push(ScriptCommand::OrderAttack {
                    ship_name,
                    target_name,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn(
            "order_follow",
            move |ship_name: String, target_name: String| {
                cmds.lock().unwrap().push(ScriptCommand::OrderFollow {
                    ship_name,
                    target_name,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn(
            "show_dialog",
            move |text: String, portrait: String, has_ok: bool, has_next: bool, has_prev: bool| {
                cmds.lock().unwrap().push(ScriptCommand::ShowDialog {
                    text,
                    portrait,
                    has_ok,
                    has_next,
                    has_prev,
                    on_ok: None,
                    on_next: None,
                    on_prev: None,
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn(
            "show_dialog",
            move |text: String,
                  portrait: String,
                  has_ok: bool,
                  has_next: bool,
                  has_prev: bool,
                  on_ok: String,
                  on_next: String,
                  on_prev: String| {
                cmds.lock().unwrap().push(ScriptCommand::ShowDialog {
                    text,
                    portrait,
                    has_ok,
                    has_next,
                    has_prev,
                    on_ok: (!on_ok.trim().is_empty()).then_some(on_ok),
                    on_next: (!on_next.trim().is_empty()).then_some(on_next),
                    on_prev: (!on_prev.trim().is_empty()).then_some(on_prev),
                });
            },
        );

        let cmds = commands.clone();
        engine.register_fn("hide_dialog", move || {
            cmds.lock().unwrap().push(ScriptCommand::HideDialog);
        });

        let cmds = commands.clone();
        engine.register_fn("set_paused", move |paused: bool| {
            cmds.lock().unwrap().push(ScriptCommand::SetPaused(paused));
        });

        let cmds = commands.clone();
        engine.register_fn("go_to_menu", move || {
            cmds.lock().unwrap().push(ScriptCommand::GoToMenu);
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_exists", move |name: String| -> bool {
            world_snapshot.entity(&name).is_some()
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_exists", move || -> bool {
            world_snapshot.entity("Player").is_some()
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_faction", move |name: String| -> String {
            world_snapshot
                .faction(&name)
                .map(|kind| faction_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_faction_id", move |name: String| -> i64 {
            world_snapshot
                .faction(&name)
                .map(|kind| kind.id())
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_team", move |name: String| -> String {
            world_snapshot
                .faction(&name)
                .map(|kind| faction_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_team_id", move |name: String| -> i64 {
            world_snapshot
                .faction(&name)
                .map(|kind| kind.id())
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_faction", move || -> String {
            world_snapshot
                .faction("Player")
                .map(|kind| faction_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_faction_id", move || -> i64 {
            world_snapshot
                .faction("Player")
                .map(|kind| kind.id())
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_team", move || -> String {
            world_snapshot
                .faction("Player")
                .map(|kind| faction_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_team_id", move || -> i64 {
            world_snapshot
                .faction("Player")
                .map(|kind| kind.id())
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_count", move || -> i64 {
            world_snapshot.count_matching(None, None) as i64
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_count", move |prefix: String| -> i64 {
            let prefix = prefix.trim().to_string();
            let prefix = (!prefix.is_empty()).then_some(prefix);
            world_snapshot
                .count_matching(prefix.as_deref(), None)
                .try_into()
                .unwrap_or(i64::MAX)
        });

        let world_snapshot = world.clone();
        engine.register_fn(
            "object_count",
            move |prefix: String, faction: String| -> i64 {
                let prefix = prefix.trim().to_string();
                let prefix = (!prefix.is_empty()).then_some(prefix);
                let faction = faction.trim().to_string();
                let faction = (!faction.is_empty()).then_some(parse_faction(&faction));
                world_snapshot
                    .count_matching(prefix.as_deref(), faction)
                    .try_into()
                    .unwrap_or(i64::MAX)
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn("object_count_by_faction", move |faction: String| -> i64 {
            world_snapshot
                .count_matching(None, Some(parse_faction(&faction)))
                .try_into()
                .unwrap_or(i64::MAX)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_count_by_team", move |faction: String| -> i64 {
            world_snapshot
                .count_matching(None, Some(parse_faction(&faction)))
                .try_into()
                .unwrap_or(i64::MAX)
        });

        let world_snapshot = world.clone();
        engine.register_fn("nearest_object", move |name: String| -> String {
            world_snapshot
                .nearest_matching(&name, None, None)
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn(
            "nearest_object_with_prefix",
            move |name: String, prefix: String| -> String {
                let prefix = prefix.trim().to_string();
                let prefix = (!prefix.is_empty()).then_some(prefix);
                world_snapshot
                    .nearest_matching(&name, prefix.as_deref(), None)
                    .unwrap_or_default()
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn(
            "nearest_object_with_faction",
            move |name: String, faction: String| -> String {
                world_snapshot
                    .nearest_matching(&name, None, Some(parse_faction(&faction)))
                    .unwrap_or_default()
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn(
            "nearest_object_with_team",
            move |name: String, faction: String| -> String {
                world_snapshot
                    .nearest_matching(&name, None, Some(parse_faction(&faction)))
                    .unwrap_or_default()
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn(
            "nearest_object_matching",
            move |name: String, prefix: String, faction: String| -> String {
                let prefix = prefix.trim().to_string();
                let prefix = (!prefix.is_empty()).then_some(prefix);
                let faction = faction.trim().to_string();
                let faction = (!faction.is_empty()).then_some(parse_faction(&faction));
                world_snapshot
                    .nearest_matching(&name, prefix.as_deref(), faction)
                    .unwrap_or_default()
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn("nearest_hostile", move |name: String| -> String {
            world_snapshot.nearest_hostile_to(&name).unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_position", move |name: String| -> rhai::Array {
            world_snapshot
                .position_of(&name)
                .map(|pos| vec![(pos.x as f64).into(), (pos.y as f64).into()])
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_position", move || -> rhai::Array {
            world_snapshot
                .position_of("Player")
                .map(|pos| vec![(pos.x as f64).into(), (pos.y as f64).into()])
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn(
            "distance_to_point",
            move |name: String, x: f64, y: f64| -> f64 {
                world_snapshot
                    .position_of(&name)
                    .map(|pos| pos.distance(Vec2::new(x as f32, y as f32)) as f64)
                    .unwrap_or(-1.0)
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn(
            "distance_to_point",
            move |name: String, x: i64, y: i64| -> f64 {
                world_snapshot
                    .position_of(&name)
                    .map(|pos| pos.distance(Vec2::new(x as f32, y as f32)) as f64)
                    .unwrap_or(-1.0)
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn("distance_between", move |a: String, b: String| -> f64 {
            match (
                world_snapshot.position_of(&a),
                world_snapshot.position_of(&b),
            ) {
                (Some(pos_a), Some(pos_b)) => pos_a.distance(pos_b) as f64,
                _ => -1.0,
            }
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_hp", move |name: String| -> f64 {
            world_snapshot
                .hp_current(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_hp_max", move |name: String| -> f64 {
            world_snapshot
                .hp_max(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_shield", move |name: String| -> f64 {
            world_snapshot
                .shield_current(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_shield_max", move |name: String| -> f64 {
            world_snapshot
                .shield_max(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_energy", move |name: String| -> f64 {
            world_snapshot
                .energy_current(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_energy_max", move |name: String| -> f64 {
            world_snapshot
                .energy_max(&name)
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_weapon_id", move |name: String| -> i64 {
            world_snapshot
                .weapon(&name)
                .map(weapon_kind_id)
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_weapon", move |name: String| -> String {
            world_snapshot
                .weapon(&name)
                .map(|kind| weapon_kind_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("object_kills", move |name: String| -> i64 {
            world_snapshot
                .kills(&name)
                .map(|value| value as i64)
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_hp", move || -> f64 {
            world_snapshot
                .hp_current("Player")
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_shield", move || -> f64 {
            world_snapshot
                .shield_current("Player")
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_energy", move || -> f64 {
            world_snapshot
                .energy_current("Player")
                .map(|value| value as f64)
                .unwrap_or(-1.0)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_weapon_id", move || -> i64 {
            world_snapshot
                .weapon("Player")
                .map(weapon_kind_id)
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_weapon", move || -> String {
            world_snapshot
                .weapon("Player")
                .map(|kind| weapon_kind_name(kind).to_string())
                .unwrap_or_default()
        });

        let world_snapshot = world.clone();
        engine.register_fn("player_kills", move || -> i64 {
            world_snapshot
                .kills("Player")
                .map(|value| value as i64)
                .unwrap_or(-1)
        });

        let world_snapshot = world.clone();
        engine.register_fn(
            "object_in_rect",
            move |name: String, min_x: f64, max_x: f64, min_y: f64, max_y: f64| -> bool {
                world_snapshot.position_of(&name).is_some_and(|pos| {
                    (pos.x as f64) >= min_x
                        && (pos.x as f64) <= max_x
                        && (pos.y as f64) >= min_y
                        && (pos.y as f64) <= max_y
                })
            },
        );

        let world_snapshot = world.clone();
        engine.register_fn(
            "object_in_rect",
            move |name: String, min_x: i64, max_x: i64, min_y: i64, max_y: i64| -> bool {
                world_snapshot.position_of(&name).is_some_and(|pos| {
                    (pos.x as i64) >= min_x
                        && (pos.x as i64) <= max_x
                        && (pos.y as i64) >= min_y
                        && (pos.y as i64) <= max_y
                })
            },
        );

        engine.register_fn("random", |max: i64| -> i64 {
            (rand::random::<f64>() * max as f64) as i64
        });

        // Run the script
        if let Err(e) = engine.run(script_text) {
            eprintln!("Script error: {}", e);
        }

        // Collect commands
        self.next_ship_id = *next_id.lock().unwrap();
        let result = commands.lock().unwrap();
        self.commands.extend(result.iter().cloned());
    }
}

pub fn process_script_commands(
    mut scripting: ResMut<ScriptingEngine>,
    mut commands: Commands,
    mut dialog_box: ResMut<DialogBox>,
    mut pause_state: ResMut<PauseState>,
    mut next_state: ResMut<NextState<AppState>>,
    asset_server: Res<AssetServer>,
    named_entities: Query<(Entity, &Name)>,
    named_world: Query<(
        &Name,
        &Transform,
        Option<&HitPoints>,
        Option<&Shield>,
        Option<&Energy>,
        Option<&Weapon>,
        Option<&Faction>,
        Option<&Player>,
        Option<&AiBrain>,
    )>,
    time: Res<Time>,
) {
    let mut world = None;
    let mut named_lookup: std::collections::HashMap<String, Entity> = named_entities
        .iter()
        .map(|(entity, name)| (name.as_str().to_string(), entity))
        .collect();

    loop {
        if let Some(ref mut timer) = scripting.pause_timer {
            timer.tick(time.delta());
            if !timer.is_finished() {
                return;
            }
            scripting.pause_timer = None;
        }

        if scripting.commands.is_empty() {
            let snapshot = world.get_or_insert_with(|| ScriptWorldSnapshot::capture(&named_world));
            if !scripting.run_scheduled_script(snapshot) {
                break;
            }
        }

        if scripting.commands.is_empty() {
            break;
        }

        let Some(cmd) = scripting.commands.pop_front() else {
            break;
        };

        match cmd {
            ScriptCommand::Pause(ms) => {
                scripting.pause_timer =
                    Some(Timer::from_seconds(ms as f32 / 1000.0, TimerMode::Once));
                return;
            }
            ScriptCommand::NextScript(path) => {
                scripting.schedule_next_script(path);
            }
            ScriptCommand::NewShip { id, kind } => {
                let ship_kind = parse_ship_kind(&kind);
                let mut pending = PendingShip::default();
                pending.kind = ship_kind;
                let config = ship_kind.base_stats();
                pending.hp = config.hp;
                pending.max_hp = config.hp;
                pending.shield = config.shield;
                pending.max_shield = config.shield;
                pending.shield_regen = config.shield_regen;
                pending.energy = config.energy;
                pending.max_energy = config.energy;
                pending.energy_regen = config.energy_regen;
                pending.max_force = config.max_force;
                pending.mass = config.mass;
                pending.turn_speed = config.turn_speed;
                scripting.pending_ships.insert(id, pending);
            }
            ScriptCommand::SetShipKind { ship_id, kind } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    let ship_kind = parse_ship_kind(&kind);
                    let config = ship_kind.base_stats();
                    ship.kind = ship_kind;
                    ship.hp = config.hp;
                    ship.max_hp = config.hp;
                    ship.shield = config.shield;
                    ship.max_shield = config.shield;
                    ship.shield_regen = config.shield_regen;
                    ship.energy = config.energy;
                    ship.max_energy = config.energy;
                    ship.energy_regen = config.energy_regen;
                    ship.max_force = config.max_force;
                    ship.mass = config.mass;
                    ship.turn_speed = config.turn_speed;
                }
            }
            ScriptCommand::SetFaction { ship_id, faction } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.faction = parse_faction(&faction);
                }
            }
            ScriptCommand::SetName { ship_id, name } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.name = name;
                }
            }
            ScriptCommand::SetPosition { ship_id, x, y } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.position = Vec2::new(x as f32, y as f32);
                }
            }
            ScriptCommand::SetHealth {
                ship_id,
                hp,
                max_hp,
            } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.hp = hp as f32;
                    ship.max_hp = max_hp as f32;
                }
            }
            ScriptCommand::SetShield {
                ship_id,
                shield,
                max_shield,
                regen,
            } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.shield = shield as f32;
                    ship.max_shield = max_shield as f32;
                    ship.shield_regen = regen as f32;
                }
            }
            ScriptCommand::SetEnergy {
                ship_id,
                energy,
                max_energy,
                regen,
            } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.energy = energy as f32;
                    ship.max_energy = max_energy as f32;
                    ship.energy_regen = regen as f32;
                }
            }
            ScriptCommand::SetMovement {
                ship_id,
                force,
                mass,
                turn_speed,
            } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.max_force = force as f32;
                    ship.mass = mass as f32;
                    ship.turn_speed = turn_speed as f32;
                }
            }
            ScriptCommand::SetWeapon { ship_id, kind } => {
                if let Some(ship) = scripting.pending_ships.get_mut(&ship_id) {
                    ship.weapon = parse_weapon_kind(&kind);
                }
            }
            ScriptCommand::SpawnShip { ship_id } => {
                if let Some(pending) = scripting.pending_ships.remove(&ship_id) {
                    let ship_name = pending.name.clone();
                    let entity =
                        spawn_ship(&mut commands, &asset_server, pending.kind, pending.position);
                    commands.entity(entity).insert((
                        pending.faction,
                        Name::new(ship_name.clone()),
                        HitPoints {
                            current: pending.hp,
                            max: pending.max_hp,
                        },
                        Shield {
                            current: pending.shield,
                            max: pending.max_shield,
                            regen_rate: pending.shield_regen,
                        },
                        Energy {
                            current: pending.energy,
                            max: pending.max_energy,
                            regen_rate: pending.energy_regen,
                        },
                        Thrust {
                            power: 0.0,
                            max_force: pending.max_force,
                        },
                        Mass(pending.mass),
                        Heading {
                            turn_speed: pending.turn_speed,
                            ..default()
                        },
                        Weapon::new(pending.weapon),
                        Firing::default(),
                        AiBrain::default(),
                        crate::vfx::particles::EngineFlame,
                    ));
                    named_lookup.insert(ship_name, entity);
                }
            }
            ScriptCommand::OrderAttack {
                ship_name,
                target_name,
            } => {
                let ship_entity = named_lookup.get(&ship_name).copied();
                let target_entity = named_lookup.get(&target_name).copied();
                if let (Some(ship), Some(target)) = (ship_entity, target_entity) {
                    commands.entity(ship).insert(AiBrain {
                        tasks: vec![AiTask::Attack(target)].into(),
                        kills: 0,
                    });
                }
            }
            ScriptCommand::OrderFollow {
                ship_name,
                target_name,
            } => {
                let ship_entity = named_lookup.get(&ship_name).copied();
                let target_entity = named_lookup.get(&target_name).copied();
                if let (Some(ship), Some(target)) = (ship_entity, target_entity) {
                    commands.entity(ship).insert(AiBrain {
                        tasks: vec![AiTask::Follow(target)].into(),
                        kills: 0,
                    });
                }
            }
            ScriptCommand::ShowDialog {
                text,
                portrait,
                has_ok,
                has_next,
                has_prev,
                on_ok,
                on_next,
                on_prev,
            } => {
                dialog_box.visible = true;
                dialog_box.text = text;
                dialog_box.show_ok = has_ok;
                dialog_box.show_next = has_next;
                dialog_box.show_prev = has_prev;
                dialog_box.on_ok = on_ok;
                dialog_box.on_next = on_next;
                dialog_box.on_prev = on_prev;
                if !portrait.is_empty() {
                    dialog_box.portrait =
                        Some(asset_server.load(format!("textures/gui/portraits/{}.png", portrait)));
                } else {
                    dialog_box.portrait = None;
                }
                pause_state.kind = PauseKind::Dialog;
            }
            ScriptCommand::HideDialog => {
                dialog_box.visible = false;
                dialog_box.portrait = None;
                dialog_box.show_ok = false;
                dialog_box.show_next = false;
                dialog_box.show_prev = false;
                dialog_box.on_ok = None;
                dialog_box.on_next = None;
                dialog_box.on_prev = None;
            }
            ScriptCommand::SetPaused(paused) => {
                if paused {
                    pause_state.kind = PauseKind::Dialog;
                } else {
                    pause_state.kind = PauseKind::None;
                }
            }
            ScriptCommand::GoToMenu => {
                pause_state.kind = PauseKind::None;
                next_state.set(AppState::MainMenu);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_rhai_scripts_enqueue_commands() {
        let script_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scripts");
        let scripts = [
            "arena.rhai",
            "test_mission1.rhai",
            "test_mission1d1_next.rhai",
            "test_mission1d1_ok.rhai",
            "test_mission1d2_ok.rhai",
            "test_mission1d4_ok.rhai",
            "test_mission1state1.rhai",
            "test_mission1state2.rhai",
            "test_mission1state3.rhai",
            "test_mission1state3_ok.rhai",
            "test_mission1state4.rhai",
            "test_mission1state4_success.rhai",
            "test_mission1state4_fail.rhai",
        ];

        for script_name in scripts {
            let source = fs::read_to_string(script_root.join(script_name))
                .unwrap_or_else(|err| panic!("failed to read {script_name}: {err}"));

            let mut scripting = ScriptingEngine::default();
            scripting.run_script(&source);

            assert!(
                !scripting.commands.is_empty(),
                "script {script_name} did not enqueue any commands"
            );
        }
    }

    #[test]
    fn world_query_api_is_available_to_rhai_scripts() {
        let mut scripting = ScriptingEngine::default();
        let mut world = ScriptWorldSnapshot::default();
        world.entities.insert(
            "Player".to_string(),
            ScriptEntitySnapshot {
                position: Vec2::new(-245.0, -10.0),
                hp: Some((12.0, 20.0)),
                shield: Some((50.0, 100.0)),
                energy: Some((80.0, 100.0)),
                weapon: Some(WeaponKind::Laser),
                kills: Some(3),
                faction: Faction::Player,
            },
        );
        world.entities.insert(
            "Transport".to_string(),
            ScriptEntitySnapshot {
                position: Vec2::new(100.0, 50.0),
                hp: Some((18.0, 20.0)),
                shield: Some((90.0, 100.0)),
                energy: Some((60.0, 100.0)),
                weapon: Some(WeaponKind::Plasma),
                kills: Some(0),
                faction: Faction::Friendly,
            },
        );
        world.entities.insert(
            "Pirate1".to_string(),
            ScriptEntitySnapshot {
                position: Vec2::new(-240.0, -9.0),
                hp: Some((10.0, 10.0)),
                shield: Some((30.0, 30.0)),
                energy: Some((100.0, 100.0)),
                weapon: Some(WeaponKind::Laser),
                kills: Some(0),
                faction: Faction::Enemy,
            },
        );

        scripting.run_script_with_world(
            r#"
                if player_exists()
                    && object_exists("Transport")
                    && object_in_rect("Player", -260, -230, -20, -5)
                    && player_hp() == 12
                    && object_shield("Transport") == 90
                    && player_weapon_id() == 2
                    && player_weapon() == "Laser"
                    && player_faction() == "Player"
                    && object_team("Transport") == "Friendly"
                    && object_count("Pirate") == 1
                    && object_count_by_faction("Enemy") == 1
                    && nearest_object_with_faction("Player", "Enemy") == "Pirate1"
                    && nearest_hostile("Transport") == "Pirate1"
                    && player_kills() == 3
                {
                    next_script("ok.rhai");
                }
            "#,
            world,
        );

        assert!(matches!(
            scripting.commands.front(),
            Some(ScriptCommand::NextScript(path)) if path == "ok.rhai"
        ));
    }

    #[test]
    fn orders_can_target_ships_spawned_in_the_same_script_tick() {
        use bevy::{asset::AssetPlugin, prelude::Scene, state::app::StatesPlugin};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
            .init_asset::<Scene>()
            .init_state::<AppState>()
            .init_resource::<DialogBox>()
            .init_resource::<PauseState>()
            .insert_resource({
                let mut scripting = ScriptingEngine::default();
                scripting.commands.extend([
                    ScriptCommand::NewShip {
                        id: 1,
                        kind: "Ship1".to_string(),
                    },
                    ScriptCommand::SetName {
                        ship_id: 1,
                        name: "Pirate1".to_string(),
                    },
                    ScriptCommand::SpawnShip { ship_id: 1 },
                    ScriptCommand::OrderAttack {
                        ship_name: "Pirate1".to_string(),
                        target_name: "Player".to_string(),
                    },
                ]);
                scripting
            })
            .add_systems(Update, process_script_commands);

        let player = app
            .world_mut()
            .spawn((
                Name::new("Player"),
                Transform::default(),
                Faction::Player,
                Player::default(),
            ))
            .id();

        app.update();

        let mut query = app.world_mut().query::<(&Name, &AiBrain)>();
        let pirate_brain = query
            .iter(app.world())
            .find_map(|(name, brain)| (name.as_str() == "Pirate1").then_some(brain))
            .expect("Pirate1 should have spawned");

        assert!(
            matches!(pirate_brain.tasks.front(), Some(AiTask::Attack(target)) if *target == player),
            "order_attack should resolve a ship spawned earlier in the same script tick"
        );
    }

    #[test]
    fn transport_dialog_waits_for_ok_before_scheduling_ambush() {
        let script_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scripts");

        let mut world = ScriptWorldSnapshot::default();
        world.entities.insert(
            "Player".to_string(),
            ScriptEntitySnapshot {
                position: Vec2::new(-245.0, -10.0),
                hp: Some((20.0, 20.0)),
                shield: Some((100.0, 100.0)),
                energy: Some((100.0, 100.0)),
                weapon: Some(WeaponKind::Plasma),
                kills: Some(0),
                faction: Faction::Player,
            },
        );
        world.entities.insert(
            "Transport".to_string(),
            ScriptEntitySnapshot {
                position: Vec2::new(-248.0, -13.0),
                hp: Some((300.0, 300.0)),
                shield: Some((150.0, 150.0)),
                energy: Some((200.0, 200.0)),
                weapon: Some(WeaponKind::Plasma),
                kills: Some(0),
                faction: Faction::Friendly,
            },
        );

        let state1 = fs::read_to_string(script_root.join("test_mission1state1.rhai")).unwrap();
        let mut scripting = ScriptingEngine::default();
        scripting.run_script_with_world(&state1, world);

        assert!(
            scripting
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::ShowDialog { .. })),
            "state1 should show the transport dialog"
        );
        assert!(
            scripting
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::OrderFollow { ship_name, target_name } if ship_name == "Transport" && target_name == "Player")),
            "transport should start following the player"
        );
        assert!(
            !scripting.commands.iter().any(|command| {
                matches!(command, ScriptCommand::NextScript(path) if path == "test_mission1state2.rhai")
                    || matches!(command, ScriptCommand::Pause(ms) if (*ms - 7000.0).abs() <= f64::EPSILON)
            }),
            "ambush should be scheduled only by the dialog OK callback"
        );

        let d2_ok = fs::read_to_string(script_root.join("test_mission1d2_ok.rhai")).unwrap();
        let mut callback = ScriptingEngine::default();
        callback.run_script(&d2_ok);

        assert!(
            callback
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::HideDialog))
        );
        assert!(
            callback
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::SetPaused(false)))
        );
        assert!(
            callback
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::NextScript(path) if path == "test_mission1state2.rhai"))
        );
        assert!(
            callback
                .commands
                .iter()
                .any(|command| matches!(command, ScriptCommand::Pause(ms) if (*ms - 7000.0).abs() <= f64::EPSILON))
        );
    }
}
