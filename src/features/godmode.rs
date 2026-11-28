use crate::game::entities::{FriendlyMinion, LocalPlayerPtrs};
use crate::game::runtime::GameRuntime;

#[derive(Default)]
pub struct GodMode {
    was_enabled: bool,
}

impl GodMode {
    pub fn tick(
        &mut self,
        enabled: bool,
        runtime: &GameRuntime,
        player: Option<LocalPlayerPtrs>,
        friendlies: &[FriendlyMinion],
    ) {
        let (Some(sdk), Some(player)) = (runtime.sdk(), player) else {
            self.was_enabled = enabled;
            return;
        };

        if enabled {
            sdk.set_god_mode(player, true);
            for f in friendlies {
                sdk.set_god_mode_raw(f.health_component, f.master, true);
            }
        } else if self.was_enabled {
            sdk.set_god_mode(player, false);
            for f in friendlies {
                sdk.set_god_mode_raw(f.health_component, f.master, false);
            }
        }
        self.was_enabled = enabled;
    }
}
