pub mod esp;
pub mod godmode;
pub mod multipliers;
pub mod noclip;

use hudhook::imgui::Ui;

use crate::core::config::Config;
use crate::game::runtime::GameRuntime;
use crate::game::state::GameState;

#[derive(Default)]
pub struct FeatureManager {
    godmode: godmode::GodMode,
    multipliers: multipliers::Multipliers,
    noclip: noclip::Noclip,
}

impl FeatureManager {
    pub fn tick(&mut self, cfg: &Config, runtime: &GameRuntime, state: &GameState) {
        self.godmode.tick(
            cfg.player.godmode,
            runtime,
            state.local_player,
            &state.friendlies,
        );

        let atk_mult = if cfg.misc.rapid_fire {
            cfg.misc.attack_speed_mult
        } else {
            1.0
        };
        self.multipliers.tick(
            cfg.combat.damage_mult,
            cfg.player.speed_mult,
            atk_mult,
            cfg.player.infinite_jump,
            cfg.misc.no_spread || cfg.misc.no_recoil,
            runtime,
            state.local_player,
            &state.friendlies,
        );

        if cfg.player.no_cooldowns
            && let (Some(sdk), Some(player)) = (runtime.sdk(), state.local_player)
        {
            sdk.clear_skill_cooldowns(player);
        }

        self.noclip.tick(
            cfg.player.noclip,
            cfg.player.noclip_speed,
            cfg.menu_open,
            runtime,
            state.local_player,
            state.camera,
        );
    }

    pub fn render(&self, ui: &Ui, cfg: &Config, state: &GameState) {
        esp::render(ui, cfg, state);
    }
}
