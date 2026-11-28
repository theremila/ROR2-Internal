use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use hudhook::mh::{MH_CreateHook, MH_DisableHook, MH_EnableHook};
use parking_lot::RwLock;

use crate::core::config;
use crate::game::entities::{EnemyEntity, FriendlyMinion};
use crate::game::runtime::GameRuntime;
use crate::game::sdk::{BulletOffsets, ProjectileOffsets};
use crate::memory;
use crate::unity::{Quat, Vec3};

type FnBulletFire = unsafe extern "C" fn(usize);
type FnProjectileFire = unsafe extern "C" fn(usize, *mut u8);
type FnAddRecoil = unsafe extern "C" fn(usize, f32, f32, f32, f32);

struct HookTargets {
    bullet_fire_addr: usize,
    bullet_fire_orig: FnBulletFire,
    bullet_offsets: BulletOffsets,
    projectile_fire_addr: usize,
    projectile_fire_orig: FnProjectileFire,
    projectile_offsets: ProjectileOffsets,
    add_recoil_addr: usize,
    add_recoil_orig: FnAddRecoil,
}

#[derive(Default)]
struct CombatContext {
    friendly_owners: Vec<usize>,
    enemy_targets: Vec<Vec3>,
}

static HOOKS: OnceLock<HookTargets> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);
static ACTIVE_CALLS: AtomicU32 = AtomicU32::new(0);
static CONTEXT: OnceLock<RwLock<CombatContext>> = OnceLock::new();

struct CallGuard;

impl CallGuard {
    fn enter() -> Self {
        ACTIVE_CALLS.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for CallGuard {
    fn drop(&mut self) {
        ACTIVE_CALLS.fetch_sub(1, Ordering::AcqRel);
    }
}

fn context_lock() -> &'static RwLock<CombatContext> {
    CONTEXT.get_or_init(|| RwLock::new(CombatContext::default()))
}

pub fn ensure_installed(runtime: &GameRuntime) {
    if INSTALLED.load(Ordering::Acquire) {
        return;
    }
    let (Some(mono), Some(sdk)) = (runtime.mono(), runtime.sdk()) else {
        return;
    };

    let Some(fire_ptr) = mono.compile_method(sdk.bullet_fire_method) else {
        return;
    };
    let Some(proj_ptr) = mono.compile_method(sdk.projectile_fire_method) else {
        return;
    };
    let Some(recoil_ptr) = mono.compile_method(sdk.add_recoil_method) else {
        return;
    };

    unsafe {
        let mut fire_orig_ptr: *mut c_void = std::ptr::null_mut();
        if MH_CreateHook(
            fire_ptr,
            detour_bullet_fire as *const () as *mut c_void,
            &mut fire_orig_ptr,
        )
        .ok()
        .is_err()
        {
            return;
        }

        let mut proj_orig_ptr: *mut c_void = std::ptr::null_mut();
        if MH_CreateHook(
            proj_ptr,
            detour_projectile_fire as *const () as *mut c_void,
            &mut proj_orig_ptr,
        )
        .ok()
        .is_err()
        {
            return;
        }

        let mut recoil_orig_ptr: *mut c_void = std::ptr::null_mut();
        if MH_CreateHook(
            recoil_ptr,
            detour_add_recoil as *const () as *mut c_void,
            &mut recoil_orig_ptr,
        )
        .ok()
        .is_err()
        {
            return;
        }

        let _ = HOOKS.set(HookTargets {
            bullet_fire_addr: fire_ptr as usize,
            bullet_fire_orig: std::mem::transmute::<*mut c_void, FnBulletFire>(fire_orig_ptr),
            bullet_offsets: sdk.bullet_offsets,
            projectile_fire_addr: proj_ptr as usize,
            projectile_fire_orig: std::mem::transmute::<*mut c_void, FnProjectileFire>(
                proj_orig_ptr,
            ),
            projectile_offsets: sdk.projectile_offsets,
            add_recoil_addr: recoil_ptr as usize,
            add_recoil_orig: std::mem::transmute::<*mut c_void, FnAddRecoil>(recoil_orig_ptr),
        });

        let _ = MH_EnableHook(fire_ptr).ok();
        let _ = MH_EnableHook(proj_ptr).ok();
        let _ = MH_EnableHook(recoil_ptr).ok();
        INSTALLED.store(true, Ordering::Release);
    }
}

pub fn uninstall() {
    if !INSTALLED.swap(false, Ordering::AcqRel) {
        return;
    }
    if let Some(h) = HOOKS.get() {
        unsafe {
            let _ = MH_DisableHook(h.bullet_fire_addr as *mut c_void).ok();
            let _ = MH_DisableHook(h.projectile_fire_addr as *mut c_void).ok();
            let _ = MH_DisableHook(h.add_recoil_addr as *mut c_void).ok();
        }
    }
    let deadline = Instant::now() + Duration::from_millis(250);
    while ACTIVE_CALLS.load(Ordering::Acquire) > 0 && Instant::now() < deadline {
        std::thread::yield_now();
    }
}

pub fn sync_context(
    local_body_object: usize,
    friendlies: &[FriendlyMinion],
    enemies: &[EnemyEntity],
) {
    let mut ctx = context_lock().write();
    ctx.friendly_owners.clear();
    if local_body_object != 0 {
        ctx.friendly_owners.push(local_body_object);
    }
    for f in friendlies {
        if f.body_object != 0 {
            ctx.friendly_owners.push(f.body_object);
        }
    }

    ctx.enemy_targets.clear();
    ctx.enemy_targets
        .extend(enemies.iter().map(|e| e.position.add_y(1.0)));
}

fn is_friendly_owner(owner: usize) -> bool {
    owner != 0 && context_lock().read().friendly_owners.contains(&owner)
}

unsafe extern "C" fn detour_bullet_fire(this: usize) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if this != 0 {
        let owner = unsafe { memory::read::<usize>(this + h.bullet_offsets.owner as usize) };
        if is_friendly_owner(owner) {
            let cfg = config::global().read().clone();

            if cfg.misc.no_spread {
                unsafe {
                    memory::write::<f32>(this + h.bullet_offsets.min_spread as usize, 0.0);
                    memory::write::<f32>(this + h.bullet_offsets.max_spread as usize, 0.0);
                    memory::write::<f32>(this + h.bullet_offsets.spread_pitch_scale as usize, 0.0);
                    memory::write::<f32>(this + h.bullet_offsets.spread_yaw_scale as usize, 0.0);
                }
            }

            if cfg.combat.wallbang {
                unsafe {
                    memory::write::<i32>(this + h.bullet_offsets.stopper_mask as usize, 0);
                }
            }

            if cfg.combat.silent_aim {
                let origin =
                    unsafe { memory::read::<Vec3>(this + h.bullet_offsets.origin as usize) };
                let aim =
                    unsafe { memory::read::<Vec3>(this + h.bullet_offsets.aim_vector as usize) };
                if let Some((best_dir, _)) =
                    find_silent_aim_target(origin, aim, cfg.combat.silent_aim_fov)
                {
                    unsafe {
                        memory::write::<Vec3>(
                            this + h.bullet_offsets.aim_vector as usize,
                            best_dir,
                        );
                    }
                }
            }
        }
    }

    unsafe { (h.bullet_fire_orig)(this) };
}

unsafe extern "C" fn detour_projectile_fire(this: usize, info_ptr: *mut u8) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if !info_ptr.is_null() {
        let base = info_ptr as usize;
        let owner = unsafe { memory::read::<usize>(base + h.projectile_offsets.owner as usize) };

        if is_friendly_owner(owner) {
            let cfg = config::global().read().clone();

            if cfg.combat.silent_aim {
                let origin =
                    unsafe { memory::read::<Vec3>(base + h.projectile_offsets.position as usize) };
                let rot =
                    unsafe { memory::read::<Quat>(base + h.projectile_offsets.rotation as usize) };
                let aim = rot.forward();

                if let Some((best_dir, target_pos)) =
                    find_silent_aim_target(origin, aim, cfg.combat.silent_aim_fov)
                    && let Some(new_rot) = Quat::look_rotation(best_dir)
                {
                    unsafe {
                        memory::write::<Quat>(
                            base + h.projectile_offsets.rotation as usize,
                            new_rot,
                        );
                        if cfg.combat.wallbang {
                            let spawn_pos = target_pos.sub(best_dir.scale(0.5));
                            memory::write::<Vec3>(
                                base + h.projectile_offsets.position as usize,
                                spawn_pos,
                            );
                        }
                    }
                }
            }
        }
    }

    unsafe { (h.projectile_fire_orig)(this, info_ptr) };
}

fn find_silent_aim_target(origin: Vec3, aim: Vec3, max_fov_deg: f32) -> Option<(Vec3, Vec3)> {
    let aim_norm = aim.normalize()?;
    let min_cos = max_fov_deg.to_radians().cos();
    let ctx = context_lock().read();

    let mut best_cos = min_cos;
    let mut best = None;

    for &pos in &ctx.enemy_targets {
        let Some(dir) = pos.sub(origin).normalize() else {
            continue;
        };
        let cos = aim_norm.dot(dir);
        if cos > best_cos {
            best_cos = cos;
            best = Some((dir, pos));
        }
    }

    best
}

unsafe extern "C" fn detour_add_recoil(
    this: usize,
    v_min: f32,
    v_max: f32,
    h_min: f32,
    h_max: f32,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    if config::global().read().misc.no_recoil {
        return;
    }
    unsafe { (h.add_recoil_orig)(this, v_min, v_max, h_min, h_max) };
}
