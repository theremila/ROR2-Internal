use crate::core::config::Config;
use crate::game::entities::{EnemyEntity, FriendlyMinion, LocalPlayerPtrs, WorldMarker};
use crate::game::runtime::GameRuntime;
use crate::unity::CameraState;

#[derive(Default)]
pub struct GameState {
    pub local_player: Option<LocalPlayerPtrs>,
    pub camera: Option<CameraState>,
    pub enemies: Vec<EnemyEntity>,
    pub friendlies: Vec<FriendlyMinion>,
    pub chests: Vec<WorldMarker>,
    pub printers: Vec<WorldMarker>,
    pub scrappers: Vec<WorldMarker>,
    pub barrels: Vec<WorldMarker>,
    pub drones: Vec<WorldMarker>,
    pub shrines: Vec<WorldMarker>,
    pub lunar: Vec<WorldMarker>,
    pub items: Vec<WorldMarker>,
    pub teleporter: Option<WorldMarker>,
    scratch: Vec<usize>,
}

impl GameState {
    pub fn update(&mut self, runtime: &GameRuntime, cfg: &Config) {
        self.local_player = runtime.local_player();
        self.enemies.clear();
        self.friendlies.clear();
        self.chests.clear();
        self.printers.clear();
        self.scrappers.clear();
        self.barrels.clear();
        self.drones.clear();
        self.shrines.clear();
        self.lunar.clear();
        self.items.clear();
        self.teleporter = None;

        let (Some(mono), Some(sdk), Some(player)) =
            (runtime.mono(), runtime.sdk(), self.local_player)
        else {
            self.camera = None;
            return;
        };

        let need_esp = cfg.esp.any_active();
        let need_camera = need_esp || cfg.player.noclip;
        let need_enemies = cfg.esp.enemies.any() || cfg.combat.silent_aim;

        self.camera = if need_camera {
            sdk.active_camera(mono, &mut self.scratch)
        } else {
            None
        };
        let cam_pos = self.camera.map(|c| c.position);

        sdk.collect_bodies(
            mono,
            player.body,
            cam_pos,
            need_enemies,
            &mut self.scratch,
            &mut self.enemies,
            &mut self.friendlies,
        );

        let Some(cam_pos) = cam_pos else {
            return;
        };

        if cfg.esp.chests.any() {
            sdk.collect_chests(mono, cam_pos, &mut self.scratch, &mut self.chests);
        }
        if cfg.esp.printers.any() {
            sdk.collect_printers(mono, cam_pos, &mut self.scratch, &mut self.printers);
        }
        if cfg.esp.scrappers.any() {
            sdk.collect_scrappers(mono, cam_pos, &mut self.scratch, &mut self.scrappers);
        }
        if cfg.esp.barrels.any() {
            sdk.collect_barrels(mono, cam_pos, &mut self.scratch, &mut self.barrels);
        }
        if cfg.esp.drones.any() || cfg.esp.shrines.any() || cfg.esp.lunar.any() {
            sdk.collect_purchaseables(
                mono,
                cam_pos,
                cfg.esp.drones.any(),
                cfg.esp.shrines.any(),
                cfg.esp.lunar.any(),
                &mut self.scratch,
                &mut self.drones,
                &mut self.shrines,
                &mut self.lunar,
            );
        }
        if cfg.esp.items.any() {
            sdk.collect_items(mono, cam_pos, &mut self.scratch, &mut self.items);
        }
        if cfg.esp.teleporter.any() {
            self.teleporter = sdk.collect_teleporter(mono, cam_pos);
        }
    }
}
