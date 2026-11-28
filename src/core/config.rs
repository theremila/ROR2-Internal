use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use crate::core::constants::{PROJECT_NAME, colors};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EspCategory {
    pub esp: bool,
    pub tracers: bool,
    pub color: [f32; 4],
}

impl Default for EspCategory {
    fn default() -> Self {
        Self::new(colors::TEXT)
    }
}

impl EspCategory {
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            esp: false,
            tracers: false,
            color,
        }
    }

    pub fn any(&self) -> bool {
        self.esp || self.tracers
    }

    pub fn tracer_color(&self) -> [f32; 4] {
        [self.color[0], self.color[1], self.color[2], self.color[3] * 0.6]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EspConfig {
    pub max_distance: f32,
    pub enemies: EspCategory,
    pub chests: EspCategory,
    pub printers: EspCategory,
    pub scrappers: EspCategory,
    pub barrels: EspCategory,
    pub drones: EspCategory,
    pub shrines: EspCategory,
    pub lunar: EspCategory,
    pub items: EspCategory,
    pub teleporter: EspCategory,
}

impl Default for EspConfig {
    fn default() -> Self {
        Self {
            max_distance: 250.0,
            enemies: EspCategory::new(colors::ENEMY),
            chests: EspCategory::new(colors::CHEST),
            printers: EspCategory::new(colors::PRINTER),
            scrappers: EspCategory::new(colors::SCRAPPER),
            barrels: EspCategory::new(colors::BARREL),
            drones: EspCategory::new(colors::DRONE),
            shrines: EspCategory::new(colors::SHRINE),
            lunar: EspCategory::new(colors::LUNAR),
            items: EspCategory::new(colors::ITEM),
            teleporter: EspCategory::new(colors::TELEPORTER),
        }
    }
}

impl EspConfig {
    pub fn any_active(&self) -> bool {
        self.enemies.any()
            || self.chests.any()
            || self.printers.any()
            || self.scrappers.any()
            || self.barrels.any()
            || self.drones.any()
            || self.shrines.any()
            || self.lunar.any()
            || self.items.any()
            || self.teleporter.any()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CombatConfig {
    pub damage_mult: f32,
    pub silent_aim: bool,
    pub silent_aim_fov: f32,
    pub wallbang: bool,
}

impl Default for CombatConfig {
    fn default() -> Self {
        Self {
            damage_mult: 1.0,
            silent_aim: false,
            silent_aim_fov: 25.0,
            wallbang: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub godmode: bool,
    pub speed_mult: f32,
    pub infinite_jump: bool,
    pub no_cooldowns: bool,
    pub noclip: bool,
    pub noclip_speed: f32,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            godmode: false,
            speed_mult: 1.0,
            infinite_jump: false,
            no_cooldowns: false,
            noclip: false,
            noclip_speed: 35.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MiscConfig {
    pub no_spread: bool,
    pub no_recoil: bool,
    pub rapid_fire: bool,
    pub attack_speed_mult: f32,
    pub watermark: bool,
}

impl Default for MiscConfig {
    fn default() -> Self {
        Self {
            no_spread: false,
            no_recoil: false,
            rapid_fire: false,
            attack_speed_mult: 3.0,
            watermark: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(skip)]
    pub menu_open: bool,
    pub combat: CombatConfig,
    pub player: PlayerConfig,
    pub esp: EspConfig,
    pub misc: MiscConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            menu_open: true,
            combat: CombatConfig::default(),
            player: PlayerConfig::default(),
            esp: EspConfig::default(),
            misc: MiscConfig::default(),
        }
    }
}

static CONFIG: OnceLock<RwLock<Config>> = OnceLock::new();

pub fn global() -> &'static RwLock<Config> {
    CONFIG.get_or_init(|| RwLock::new(load_from_disk().unwrap_or_default()))
}

fn config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join(PROJECT_NAME).join("config.json");
    }
    PathBuf::from(format!("{PROJECT_NAME}.json"))
}

pub fn load_from_disk() -> Option<Config> {
    let raw = fs::read_to_string(config_path()).ok()?;
    let mut cfg: Config = serde_json::from_str(&raw).ok()?;
    cfg.menu_open = true;
    Some(cfg)
}

pub fn save(cfg: &Config) -> bool {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(cfg) else {
        return false;
    };
    fs::write(path, json).is_ok()
}

pub fn reload_into(cfg: &mut Config) -> bool {
    let Some(mut loaded) = load_from_disk() else {
        return false;
    };
    loaded.menu_open = cfg.menu_open;
    *cfg = loaded;
    true
}
