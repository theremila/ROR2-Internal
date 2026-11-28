use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use crate::core::constants::{
    KEY_BACK, KEY_BOOST, KEY_DOWN, KEY_FORWARD, KEY_LEFT, KEY_RIGHT, KEY_UP,
};
use crate::game::entities::LocalPlayerPtrs;
use crate::game::runtime::GameRuntime;
use crate::unity::{CameraState, Vec3};

#[derive(Default)]
pub struct Noclip {
    was_enabled: bool,
}

impl Noclip {
    pub fn tick(
        &mut self,
        enabled: bool,
        speed: f32,
        menu_open: bool,
        runtime: &GameRuntime,
        player: Option<LocalPlayerPtrs>,
        camera: Option<CameraState>,
    ) {
        let (Some(sdk), Some(player)) = (runtime.sdk(), player) else {
            self.was_enabled = false;
            return;
        };

        if !enabled {
            if self.was_enabled {
                sdk.set_noclip(player, false, Some(Vec3::default()));
                self.was_enabled = false;
            }
            return;
        }

        let vel = if menu_open {
            Vec3::default()
        } else if let Some(cam) = camera {
            compute_flight_velocity(cam, speed)
        } else {
            Vec3::default()
        };

        sdk.set_noclip(player, true, Some(vel));
        self.was_enabled = true;
    }
}

fn is_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16) & 0x8000 != 0 }
}

fn compute_flight_velocity(cam: CameraState, speed: f32) -> Vec3 {
    let fwd = cam.rotation.forward();
    let right = cam.rotation.right();
    let up = Vec3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };

    let mut dir = Vec3::default();
    if is_down(KEY_FORWARD) {
        dir = dir.add(fwd);
    }
    if is_down(KEY_BACK) {
        dir = dir.sub(fwd);
    }
    if is_down(KEY_RIGHT) {
        dir = dir.add(right);
    }
    if is_down(KEY_LEFT) {
        dir = dir.sub(right);
    }
    if is_down(KEY_UP) {
        dir = dir.add(up);
    }
    if is_down(KEY_DOWN) {
        dir = dir.sub(up);
    }

    let mult = if is_down(KEY_BOOST) { speed * 2.0 } else { speed };
    dir.normalize().map(|d| d.scale(mult)).unwrap_or_default()
}
