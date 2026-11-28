use hudhook::imgui::{Condition, Ui};

use crate::core::config::{self, Config, EspCategory};
use crate::core::constants::{
    ATK_SPEED_MAX, ATK_SPEED_MIN, DAMAGE_MULT_MAX, DAMAGE_MULT_MIN, ESP_DIST_MAX, ESP_DIST_MIN,
    MENU_POS, MENU_SIZE, NOCLIP_SPEED_MAX, NOCLIP_SPEED_MIN, PROJECT_NAME, SILENT_FOV_MAX,
    SILENT_FOV_MIN, SPEED_MULT_MAX, SPEED_MULT_MIN,
};

pub fn render(ui: &Ui, cfg: &mut Config) {
    let mut opened = cfg.menu_open;

    ui.window(PROJECT_NAME)
        .opened(&mut opened)
        .size(MENU_SIZE, Condition::FirstUseEver)
        .position(MENU_POS, Condition::FirstUseEver)
        .build(|| {
            let Some(_tabs) = ui.tab_bar("tabs") else {
                return;
            };

            if let Some(_tab) = ui.tab_item("Combat") {
                ui.spacing();
                ui.checkbox("Silent Aim", &mut cfg.combat.silent_aim);
                if cfg.combat.silent_aim {
                    ui.slider_config("Aim FOV", SILENT_FOV_MIN, SILENT_FOV_MAX)
                        .display_format("%.0f deg")
                        .build(&mut cfg.combat.silent_aim_fov);
                }
                ui.checkbox("Wallbang", &mut cfg.combat.wallbang);
                ui.separator();
                ui.slider_config("Damage", DAMAGE_MULT_MIN, DAMAGE_MULT_MAX)
                    .display_format("%.1fx")
                    .build(&mut cfg.combat.damage_mult);
            }

            if let Some(_tab) = ui.tab_item("Player") {
                ui.spacing();
                ui.checkbox("God Mode", &mut cfg.player.godmode);
                ui.checkbox("Infinite Jump", &mut cfg.player.infinite_jump);
                ui.checkbox("No Cooldowns", &mut cfg.player.no_cooldowns);
                ui.checkbox("Noclip", &mut cfg.player.noclip);
                if cfg.player.noclip {
                    ui.slider_config("Noclip Speed", NOCLIP_SPEED_MIN, NOCLIP_SPEED_MAX)
                        .display_format("%.0f")
                        .build(&mut cfg.player.noclip_speed);
                }
                ui.separator();
                ui.slider_config("Speed", SPEED_MULT_MIN, SPEED_MULT_MAX)
                    .display_format("%.1fx")
                    .build(&mut cfg.player.speed_mult);
            }

            if let Some(_tab) = ui.tab_item("ESP") {
                ui.spacing();
                ui.slider_config("Max Distance", ESP_DIST_MIN, ESP_DIST_MAX)
                    .display_format("%.0fm")
                    .build(&mut cfg.esp.max_distance);
                ui.separator();

                esp_row(ui, "Enemies", &mut cfg.esp.enemies);
                esp_row(ui, "Chests", &mut cfg.esp.chests);
                esp_row(ui, "Printers / Shops", &mut cfg.esp.printers);
                esp_row(ui, "Scrappers", &mut cfg.esp.scrappers);
                esp_row(ui, "Barrels", &mut cfg.esp.barrels);
                esp_row(ui, "Drones", &mut cfg.esp.drones);
                esp_row(ui, "Shrines", &mut cfg.esp.shrines);
                esp_row(ui, "Lunar", &mut cfg.esp.lunar);
                esp_row(ui, "Items / Gems", &mut cfg.esp.items);
                esp_row(ui, "Teleporter", &mut cfg.esp.teleporter);
            }

            if let Some(_tab) = ui.tab_item("Misc") {
                ui.spacing();
                ui.checkbox("No Spread", &mut cfg.misc.no_spread);
                ui.checkbox("No Recoil", &mut cfg.misc.no_recoil);
                ui.checkbox("Rapid Fire", &mut cfg.misc.rapid_fire);
                if cfg.misc.rapid_fire {
                    ui.slider_config("Attack Speed", ATK_SPEED_MIN, ATK_SPEED_MAX)
                        .display_format("%.1fx")
                        .build(&mut cfg.misc.attack_speed_mult);
                }
                ui.separator();
                ui.checkbox("Watermark", &mut cfg.misc.watermark);
                ui.separator();
                if ui.button("Save Config") {
                    config::save(cfg);
                }
                ui.same_line();
                if ui.button("Load Config") {
                    config::reload_into(cfg);
                }
                ui.spacing();
                if ui.button("Unload") {
                    crate::hook::eject_cleanly();
                }
            }
        });

    cfg.menu_open = opened;
}

fn esp_row(ui: &Ui, label: &str, cat: &mut EspCategory) {
    let _id = ui.push_id(label);
    ui.color_edit4_config("##col", &mut cat.color)
        .inputs(false)
        .label(false)
        .build();
    ui.same_line();
    ui.checkbox(format!("{label}##esp"), &mut cat.esp);
    ui.same_line_with_pos(225.0);
    ui.checkbox("Tracers##tr", &mut cat.tracers);
}
