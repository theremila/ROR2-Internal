use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_A, VK_D, VK_DELETE, VK_END, VK_LCONTROL, VK_LSHIFT, VK_S, VK_SPACE, VK_W,
};

pub const PROJECT_NAME: &str = "opezdolsense";

pub const KEY_MENU: u16 = VK_DELETE.0;
pub const KEY_EJECT: u16 = VK_END.0;
pub const KEY_FORWARD: i32 = VK_W.0 as i32;
pub const KEY_BACK: i32 = VK_S.0 as i32;
pub const KEY_LEFT: i32 = VK_A.0 as i32;
pub const KEY_RIGHT: i32 = VK_D.0 as i32;
pub const KEY_UP: i32 = VK_SPACE.0 as i32;
pub const KEY_DOWN: i32 = VK_LCONTROL.0 as i32;
pub const KEY_BOOST: i32 = VK_LSHIFT.0 as i32;

pub const DAMAGE_MULT_MIN: f32 = 1.0;
pub const DAMAGE_MULT_MAX: f32 = 20.0;

pub const SPEED_MULT_MIN: f32 = 1.0;
pub const SPEED_MULT_MAX: f32 = 10.0;

pub const NOCLIP_SPEED_MIN: f32 = 10.0;
pub const NOCLIP_SPEED_MAX: f32 = 150.0;

pub const ATK_SPEED_MIN: f32 = 1.0;
pub const ATK_SPEED_MAX: f32 = 10.0;

pub const SILENT_FOV_MIN: f32 = 2.0;
pub const SILENT_FOV_MAX: f32 = 180.0;

pub const ESP_DIST_MIN: f32 = 25.0;
pub const ESP_DIST_MAX: f32 = 500.0;

pub const TEAM_PLAYER: i8 = 1;
pub const COST_LUNAR_COIN: i32 = 3;

pub const MENU_SIZE: [f32; 2] = [400.0, 370.0];
pub const MENU_POS: [f32; 2] = [60.0, 60.0];
pub const WATERMARK_POS: [f32; 2] = [14.0, 14.0];

pub mod colors {
    pub const ENEMY: [f32; 4] = [0.95, 0.32, 0.32, 0.92];
    pub const CHEST: [f32; 4] = [0.98, 0.80, 0.25, 0.92];
    pub const PRINTER: [f32; 4] = [0.25, 0.92, 0.85, 0.92];
    pub const SCRAPPER: [f32; 4] = [0.95, 0.55, 0.25, 0.92];
    pub const BARREL: [f32; 4] = [0.78, 0.68, 0.50, 0.88];
    pub const DRONE: [f32; 4] = [0.35, 0.78, 0.98, 0.92];
    pub const SHRINE: [f32; 4] = [0.76, 0.45, 0.98, 0.92];
    pub const LUNAR: [f32; 4] = [0.45, 0.68, 1.0, 0.95];
    pub const ITEM: [f32; 4] = [0.35, 0.95, 0.55, 0.92];
    pub const TELEPORTER: [f32; 4] = [1.0, 0.45, 0.15, 0.95];

    pub const HEALTH_BG: [f32; 4] = [0.05, 0.05, 0.05, 0.75];
    pub const HEALTH_FG: [f32; 4] = [0.30, 0.90, 0.45, 0.95];
    pub const TEXT: [f32; 4] = [1.0, 1.0, 1.0, 0.95];
    pub const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.85];
}
