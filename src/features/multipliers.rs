use crate::game::entities::{BaseStats, FriendlyMinion, LocalPlayerPtrs};
use crate::game::runtime::GameRuntime;
use crate::game::sdk::Ror2Sdk;

#[derive(Default)]
struct TrackedBody {
    ptr: usize,
    base: BaseStats,
    last_damage: f32,
    last_speed: f32,
    last_attack_speed: f32,
    last_infinite_jump: bool,
}

impl TrackedBody {
    fn apply(
        &mut self,
        sdk: &Ror2Sdk,
        body: usize,
        dmg_mult: f32,
        spd_mult: f32,
        atk_mult: f32,
        infinite_jump: bool,
    ) {
        let cur = sdk.read_base_stats(body);
        if cur.base_damage <= 0.0 || cur.base_move_speed < 0.0 {
            return;
        }

        let new_body = self.ptr != body;
        if new_body {
            self.ptr = body;
            self.base = cur;
            self.last_damage = 1.0;
            self.last_speed = 1.0;
            self.last_attack_speed = 1.0;
            self.last_infinite_jump = false;
        }

        let exp_dmg = self.base.base_damage * dmg_mult;
        let exp_spd = self.base.base_move_speed * spd_mult;
        let exp_atk = self.base.base_attack_speed * atk_mult;
        let exp_jmp = if infinite_jump {
            999
        } else {
            self.base.base_jump_count
        };

        let changed = (dmg_mult - self.last_damage).abs() > 0.001
            || (spd_mult - self.last_speed).abs() > 0.001
            || (atk_mult - self.last_attack_speed).abs() > 0.001
            || infinite_jump != self.last_infinite_jump;

        let drifted = (cur.base_damage - exp_dmg).abs() > 0.01
            || (cur.base_move_speed - exp_spd).abs() > 0.01
            || (cur.base_attack_speed - exp_atk).abs() > 0.01
            || cur.base_jump_count != exp_jmp;

        if new_body || changed || drifted {
            sdk.write_scaled_stats(body, self.base, dmg_mult, spd_mult, atk_mult, infinite_jump);
            self.last_damage = dmg_mult;
            self.last_speed = spd_mult;
            self.last_attack_speed = atk_mult;
            self.last_infinite_jump = infinite_jump;
        }
    }
}

#[derive(Default)]
pub struct Multipliers {
    player: TrackedBody,
    minions: Vec<TrackedBody>,
}

impl Multipliers {
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        damage_mult: f32,
        speed_mult: f32,
        attack_speed_mult: f32,
        infinite_jump: bool,
        clear_bloom: bool,
        runtime: &GameRuntime,
        player: Option<LocalPlayerPtrs>,
        friendlies: &[FriendlyMinion],
    ) {
        let (Some(sdk), Some(player)) = (runtime.sdk(), player) else {
            self.player.ptr = 0;
            self.minions.clear();
            return;
        };

        if clear_bloom {
            sdk.clear_spread_bloom(player.body);
        }

        self.player.apply(
            sdk,
            player.body,
            damage_mult,
            speed_mult,
            attack_speed_mult,
            infinite_jump,
        );

        // Keep only still-alive friendly minions/turrets and scale their damage & attack speed.
        self.minions
            .retain(|m| friendlies.iter().any(|f| f.body == m.ptr));

        for f in friendlies {
            if let Some(entry) = self.minions.iter_mut().find(|m| m.ptr == f.body) {
                entry.apply(sdk, f.body, damage_mult, 1.0, attack_speed_mult, false);
            } else {
                let mut entry = TrackedBody::default();
                entry.apply(sdk, f.body, damage_mult, 1.0, attack_speed_mult, false);
                if entry.ptr != 0 {
                    self.minions.push(entry);
                }
            }
        }
    }
}
