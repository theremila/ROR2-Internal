use std::ffi::c_void;

use crate::core::constants::{COST_LUNAR_COIN, TEAM_PLAYER};
use crate::game::entities::{BaseStats, EnemyEntity, FriendlyMinion, LocalPlayerPtrs, WorldMarker};
use crate::memory;
use crate::mono::{MonoApi, MonoClass, MonoClassField, MonoMethod, MonoObject};
use crate::unity::{self, CameraState, Vec3};

#[derive(Clone, Copy)]
pub struct BulletOffsets {
    pub owner: u32,
    pub origin: u32,
    pub aim_vector: u32,
    pub stopper_mask: u32,
    pub min_spread: u32,
    pub max_spread: u32,
    pub spread_pitch_scale: u32,
    pub spread_yaw_scale: u32,
}

#[derive(Clone, Copy)]
pub struct ProjectileOffsets {
    pub position: u32,
    pub rotation: u32,
    pub owner: u32,
}

pub struct Ror2Sdk {
    unity_cached_ptr: u32,
    component_get_transform: *mut MonoMethod,
    transform_get_position_injected: *mut MonoMethod,

    get_first_local_user: *mut MonoMethod,
    local_user_cached_master: u32,
    local_user_cached_body: u32,
    local_user_cached_body_object: u32,

    master_god_mode: u32,
    master_resolved_body_instance: u32,

    body_cls: *mut MonoClass,
    body_instances_field: *mut MonoClassField,
    body_master: u32,
    body_health_component: u32,
    body_team_component: u32,
    body_motor: u32,
    body_skill_locator: u32,
    body_prev_pos: u32,
    body_max_health: u32,
    body_base_damage: u32,
    body_level_damage: u32,
    body_base_move_speed: u32,
    body_level_move_speed: u32,
    body_base_attack_speed: u32,
    body_level_attack_speed: u32,
    body_base_jump_count: u32,
    body_max_jump_count: u32,
    body_spread_bloom: u32,
    body_stats_dirty: u32,

    motor_velocity: u32,
    motor_use_gravity: u32,
    motor_is_flying: u32,
    bcc_kcc_motor: u32,
    kcc_solve_collisions: u32,
    kcc_solve_grounding: u32,

    skill_slots: [u32; 4],
    skill_recharge_interval: u32,
    skill_recharge_stopwatch: u32,

    team_index: u32,
    hc_health: u32,
    hc_god_mode: u32,

    cam_rig_cls: *mut MonoClass,
    cam_rig_instances_field: *mut MonoClassField,
    cam_rig_current_state: u32,

    tracker_cls: *mut MonoClass,
    tracker_lists_field: *mut MonoClassField,

    chest_type_obj: *mut MonoObject,
    chest_is_opened: u32,

    shop_type_obj: *mut MonoObject,
    shop_purchased: u32,

    scrapper_type_obj: *mut MonoObject,

    barrel_type_obj: *mut MonoObject,
    barrel_opened: u32,

    purchase_type_obj: *mut MonoObject,
    purchase_available: u32,
    purchase_cost_type: u32,
    purchase_is_drone: u32,
    purchase_is_shrine: u32,

    pickup_type_obj: *mut MonoObject,
    pickup_consumed: u32,

    tp_cls: *mut MonoClass,
    tp_instance_field: *mut MonoClassField,

    pub bullet_fire_method: *mut MonoMethod,
    pub bullet_offsets: BulletOffsets,
    pub projectile_fire_method: *mut MonoMethod,
    pub projectile_offsets: ProjectileOffsets,
    pub add_recoil_method: *mut MonoMethod,
}

unsafe impl Send for Ror2Sdk {}
unsafe impl Sync for Ror2Sdk {}

impl Ror2Sdk {
    pub fn resolve(mono: &MonoApi) -> Option<Self> {
        let ror2 = mono.find_image("RoR2")?;
        let unity_core = mono.find_image("UnityEngine.CoreModule")?;
        let kcc = mono.find_image("KinematicCharacterController")?;

        let unity_obj_cls = mono.find_class(unity_core, "UnityEngine", "Object")?;
        let unity_cached_ptr = mono.field_offset(unity_obj_cls, "m_CachedPtr")?;

        let comp_cls = mono.find_class(unity_core, "UnityEngine", "Component")?;
        let component_get_transform = mono.find_method(comp_cls, "get_transform", 0)?;

        let transform_cls = mono.find_class(unity_core, "UnityEngine", "Transform")?;
        let transform_get_position_injected =
            mono.find_method(transform_cls, "get_position_Injected", 1)?;

        let lum_cls = mono.find_class(ror2, "RoR2", "LocalUserManager")?;
        let get_first_local_user = mono.find_method(lum_cls, "GetFirstLocalUser", 0)?;

        let local_user_cls = mono.find_class(ror2, "RoR2", "LocalUser")?;
        let local_user_cached_master =
            mono.field_offset(local_user_cls, "<cachedMaster>k__BackingField")?;
        let local_user_cached_body =
            mono.field_offset(local_user_cls, "<cachedBody>k__BackingField")?;
        let local_user_cached_body_object =
            mono.field_offset(local_user_cls, "<cachedBodyObject>k__BackingField")?;

        let master_cls = mono.find_class(ror2, "RoR2", "CharacterMaster")?;
        let master_god_mode = mono.field_offset(master_cls, "godMode")?;
        let master_resolved_body_instance =
            mono.field_offset(master_cls, "resolvedBodyInstance")?;

        let body_cls = mono.find_class(ror2, "RoR2", "CharacterBody")?;
        let body_instances_field = mono.find_field(body_cls, "instancesList")?;
        let body_master = mono.field_offset(body_cls, "_master")?;
        let body_health_component =
            mono.field_offset(body_cls, "<healthComponent>k__BackingField")?;
        let body_team_component = mono.field_offset(body_cls, "<teamComponent>k__BackingField")?;
        let body_motor = mono.field_offset(body_cls, "<characterMotor>k__BackingField")?;
        let body_skill_locator = mono.field_offset(body_cls, "<skillLocator>k__BackingField")?;
        let body_prev_pos = mono.field_offset(body_cls, "previousPosition")?;
        let body_max_health = mono.field_offset(body_cls, "<maxHealth>k__BackingField")?;
        let body_base_damage = mono.field_offset(body_cls, "baseDamage")?;
        let body_level_damage = mono.field_offset(body_cls, "levelDamage")?;
        let body_base_move_speed = mono.field_offset(body_cls, "baseMoveSpeed")?;
        let body_level_move_speed = mono.field_offset(body_cls, "levelMoveSpeed")?;
        let body_base_attack_speed = mono.field_offset(body_cls, "baseAttackSpeed")?;
        let body_level_attack_speed = mono.field_offset(body_cls, "levelAttackSpeed")?;
        let body_base_jump_count = mono.field_offset(body_cls, "baseJumpCount")?;
        let body_max_jump_count = mono.field_offset(body_cls, "<maxJumpCount>k__BackingField")?;
        let body_spread_bloom = mono.field_offset(body_cls, "spreadBloomInternal")?;
        let body_stats_dirty = mono.field_offset(body_cls, "statsDirty")?;

        let motor_cls = mono.find_class(ror2, "RoR2", "CharacterMotor")?;
        let motor_velocity = mono.field_offset(motor_cls, "velocity")?;
        let motor_use_gravity = mono.field_offset(motor_cls, "<useGravity>k__BackingField")?;
        let motor_is_flying = mono.field_offset(motor_cls, "<isFlying>k__BackingField")?;

        let bcc_cls = mono.find_class(kcc, "KinematicCharacterController", "BaseCharacterController")?;
        let bcc_kcc_motor = mono.field_offset(bcc_cls, "<Motor>k__BackingField")?;

        let kcc_cls = mono.find_class(kcc, "KinematicCharacterController", "KinematicCharacterMotor")?;
        let kcc_solve_collisions = mono.field_offset(kcc_cls, "_solveMovementCollisions")?;
        let kcc_solve_grounding = mono.field_offset(kcc_cls, "_solveGrounding")?;

        let skill_loc_cls = mono.find_class(ror2, "RoR2", "SkillLocator")?;
        let skill_slots = [
            mono.field_offset(skill_loc_cls, "primary")?,
            mono.field_offset(skill_loc_cls, "secondary")?,
            mono.field_offset(skill_loc_cls, "utility")?,
            mono.field_offset(skill_loc_cls, "special")?,
        ];

        let generic_skill_cls = mono.find_class(ror2, "RoR2", "GenericSkill")?;
        let skill_recharge_interval =
            mono.field_offset(generic_skill_cls, "finalRechargeInterval")?;
        let skill_recharge_stopwatch =
            mono.field_offset(generic_skill_cls, "baseRechargeStopwatch")?;

        let team_cls = mono.find_class(ror2, "RoR2", "TeamComponent")?;
        let team_index = mono.field_offset(team_cls, "_teamIndex")?;

        let hc_cls = mono.find_class(ror2, "RoR2", "HealthComponent")?;
        let hc_health = mono.field_offset(hc_cls, "health")?;
        let hc_god_mode = mono.field_offset(hc_cls, "<godMode>k__BackingField")?;

        let cam_rig_cls = mono.find_class(ror2, "RoR2", "CameraRigController")?;
        let cam_rig_instances_field = mono.find_field(cam_rig_cls, "instancesList")?;
        let cam_rig_current_state = mono.field_offset(cam_rig_cls, "currentCameraState")?;

        let tracker_cls = mono.find_class(ror2, "RoR2", "InstanceTracker")?;
        let tracker_lists_field = mono.find_field(tracker_cls, "instancesLists")?;

        let chest_cls = mono.find_class(ror2, "RoR2", "ChestBehavior")?;
        let chest_type_obj = mono.type_object(chest_cls)?;
        let chest_is_opened = mono.field_offset(chest_cls, "isChestOpened")?;

        let shop_cls = mono.find_class(ror2, "RoR2", "ShopTerminalBehavior")?;
        let shop_type_obj = mono.type_object(shop_cls)?;
        let shop_purchased = mono.field_offset(shop_cls, "hasBeenPurchased")?;

        let scrapper_cls = mono.find_class(ror2, "RoR2", "ScrapperController")?;
        let scrapper_type_obj = mono.type_object(scrapper_cls)?;

        let barrel_cls = mono.find_class(ror2, "RoR2", "BarrelInteraction")?;
        let barrel_type_obj = mono.type_object(barrel_cls)?;
        let barrel_opened = mono.field_offset(barrel_cls, "opened")?;

        let purchase_cls = mono.find_class(ror2, "RoR2", "PurchaseInteraction")?;
        let purchase_type_obj = mono.type_object(purchase_cls)?;
        let purchase_available = mono.field_offset(purchase_cls, "available")?;
        let purchase_cost_type = mono.field_offset(purchase_cls, "costType")?;
        let purchase_is_drone = mono.field_offset(purchase_cls, "isDrone")?;
        let purchase_is_shrine = mono.field_offset(purchase_cls, "isShrine")?;

        let pickup_cls = mono.find_class(ror2, "RoR2", "GenericPickupController")?;
        let pickup_type_obj = mono.type_object(pickup_cls)?;
        let pickup_consumed = mono.field_offset(pickup_cls, "consumed")?;

        let tp_cls = mono.find_class(ror2, "RoR2", "TeleporterInteraction")?;
        let tp_instance_field = mono.find_field(tp_cls, "<instance>k__BackingField")?;

        let bullet_cls = mono.find_class(ror2, "RoR2", "BulletAttack")?;
        let bullet_fire_method = mono.find_method(bullet_cls, "Fire", 0)?;
        let bullet_offsets = BulletOffsets {
            owner: mono.field_offset(bullet_cls, "owner")?,
            origin: mono.field_offset(bullet_cls, "origin")?,
            aim_vector: mono.field_offset(bullet_cls, "_aimVector")?,
            stopper_mask: mono.field_offset(bullet_cls, "stopperMask")?,
            min_spread: mono.field_offset(bullet_cls, "minSpread")?,
            max_spread: mono.field_offset(bullet_cls, "maxSpread")?,
            spread_pitch_scale: mono.field_offset(bullet_cls, "spreadPitchScale")?,
            spread_yaw_scale: mono.field_offset(bullet_cls, "spreadYawScale")?,
        };

        let pm_cls = mono.find_class(ror2, "RoR2.Projectile", "ProjectileManager")?;
        let projectile_fire_method = mono.find_method(pm_cls, "FireProjectile", 1)?;

        let fpi_cls = mono.find_class(ror2, "RoR2.Projectile", "FireProjectileInfo")?;
        // Value type: subtract 0x10 MonoObject header to get unboxed struct offset.
        let projectile_offsets = ProjectileOffsets {
            position: mono.field_offset(fpi_cls, "position")?.saturating_sub(0x10),
            rotation: mono.field_offset(fpi_cls, "rotation")?.saturating_sub(0x10),
            owner: mono.field_offset(fpi_cls, "owner")?.saturating_sub(0x10),
        };

        let cam_target_cls = mono.find_class(ror2, "RoR2", "CameraTargetParams")?;
        let add_recoil_method = mono.find_method(cam_target_cls, "AddRecoil", 4)?;

        Some(Self {
            unity_cached_ptr,
            component_get_transform,
            transform_get_position_injected,
            get_first_local_user,
            local_user_cached_master,
            local_user_cached_body,
            local_user_cached_body_object,
            master_god_mode,
            master_resolved_body_instance,
            body_cls,
            body_instances_field,
            body_master,
            body_health_component,
            body_team_component,
            body_motor,
            body_skill_locator,
            body_prev_pos,
            body_max_health,
            body_base_damage,
            body_level_damage,
            body_base_move_speed,
            body_level_move_speed,
            body_base_attack_speed,
            body_level_attack_speed,
            body_base_jump_count,
            body_max_jump_count,
            body_spread_bloom,
            body_stats_dirty,
            motor_velocity,
            motor_use_gravity,
            motor_is_flying,
            bcc_kcc_motor,
            kcc_solve_collisions,
            kcc_solve_grounding,
            skill_slots,
            skill_recharge_interval,
            skill_recharge_stopwatch,
            team_index,
            hc_health,
            hc_god_mode,
            cam_rig_cls,
            cam_rig_instances_field,
            cam_rig_current_state,
            tracker_cls,
            tracker_lists_field,
            chest_type_obj,
            chest_is_opened,
            shop_type_obj,
            shop_purchased,
            scrapper_type_obj,
            barrel_type_obj,
            barrel_opened,
            purchase_type_obj,
            purchase_available,
            purchase_cost_type,
            purchase_is_drone,
            purchase_is_shrine,
            pickup_type_obj,
            pickup_consumed,
            tp_cls,
            tp_instance_field,
            bullet_fire_method,
            bullet_offsets,
            projectile_fire_method,
            projectile_offsets,
            add_recoil_method,
        })
    }

    fn alive_or_zero(&self, ptr: usize) -> usize {
        if unsafe { unity::is_object_alive(ptr, self.unity_cached_ptr) } {
            ptr
        } else {
            0
        }
    }

    pub fn local_player(&self, mono: &MonoApi) -> Option<LocalPlayerPtrs> {
        let local_user = unsafe {
            mono.invoke(
                self.get_first_local_user,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        }? as usize;

        let master =
            unsafe { memory::read::<usize>(local_user + self.local_user_cached_master as usize) };
        let body =
            unsafe { memory::read::<usize>(local_user + self.local_user_cached_body as usize) };
        let body_object = unsafe {
            memory::read::<usize>(local_user + self.local_user_cached_body_object as usize)
        };

        if self.alive_or_zero(body) == 0 {
            return None;
        }

        let hc = self
            .alive_or_zero(unsafe { memory::read::<usize>(body + self.body_health_component as usize) });
        if hc == 0 {
            return None;
        }

        let motor = self.alive_or_zero(unsafe { memory::read::<usize>(body + self.body_motor as usize) });
        let skill_locator = self
            .alive_or_zero(unsafe { memory::read::<usize>(body + self.body_skill_locator as usize) });

        Some(LocalPlayerPtrs {
            master: self.alive_or_zero(master),
            body,
            body_object,
            health_component: hc,
            motor,
            skill_locator,
        })
    }

    pub fn set_god_mode_raw(&self, hc: usize, master: usize, enabled: bool) {
        let flag = u8::from(enabled);
        unsafe {
            if hc != 0 {
                memory::write::<u8>(hc + self.hc_god_mode as usize, flag);
            }
            if master != 0 {
                memory::write::<u8>(master + self.master_god_mode as usize, flag);
            }
        }
    }

    pub fn set_god_mode(&self, player: LocalPlayerPtrs, enabled: bool) {
        self.set_god_mode_raw(player.health_component, player.master, enabled);
    }

    pub fn read_base_stats(&self, body: usize) -> BaseStats {
        unsafe {
            BaseStats {
                base_damage: memory::read::<f32>(body + self.body_base_damage as usize),
                level_damage: memory::read::<f32>(body + self.body_level_damage as usize),
                base_move_speed: memory::read::<f32>(body + self.body_base_move_speed as usize),
                level_move_speed: memory::read::<f32>(body + self.body_level_move_speed as usize),
                base_attack_speed: memory::read::<f32>(body + self.body_base_attack_speed as usize),
                level_attack_speed: memory::read::<f32>(
                    body + self.body_level_attack_speed as usize,
                ),
                base_jump_count: memory::read::<i32>(body + self.body_base_jump_count as usize),
            }
        }
    }

    pub fn write_scaled_stats(
        &self,
        body: usize,
        orig: BaseStats,
        dmg_mult: f32,
        spd_mult: f32,
        atk_mult: f32,
        infinite_jump: bool,
    ) {
        unsafe {
            memory::write::<f32>(body + self.body_base_damage as usize, orig.base_damage * dmg_mult);
            memory::write::<f32>(
                body + self.body_level_damage as usize,
                orig.level_damage * dmg_mult,
            );
            memory::write::<f32>(
                body + self.body_base_move_speed as usize,
                orig.base_move_speed * spd_mult,
            );
            memory::write::<f32>(
                body + self.body_level_move_speed as usize,
                orig.level_move_speed * spd_mult,
            );
            memory::write::<f32>(
                body + self.body_base_attack_speed as usize,
                orig.base_attack_speed * atk_mult,
            );
            memory::write::<f32>(
                body + self.body_level_attack_speed as usize,
                orig.level_attack_speed * atk_mult,
            );
            let jump_count = if infinite_jump { 999 } else { orig.base_jump_count };
            memory::write::<i32>(body + self.body_base_jump_count as usize, jump_count);
            if infinite_jump {
                memory::write::<i32>(body + self.body_max_jump_count as usize, 999);
            }
            memory::write::<u8>(body + self.body_stats_dirty as usize, 1);
        }
    }

    pub fn clear_spread_bloom(&self, body: usize) {
        unsafe {
            memory::write::<f32>(body + self.body_spread_bloom as usize, 0.0);
        }
    }

    pub fn set_noclip(&self, player: LocalPlayerPtrs, enabled: bool, velocity: Option<Vec3>) {
        if player.motor == 0 {
            return;
        }
        unsafe {
            let kcc_motor = self.alive_or_zero(memory::read::<usize>(
                player.motor + self.bcc_kcc_motor as usize,
            ));
            let collide = u8::from(!enabled);
            if kcc_motor != 0 {
                memory::write::<u8>(kcc_motor + self.kcc_solve_collisions as usize, collide);
                memory::write::<u8>(kcc_motor + self.kcc_solve_grounding as usize, collide);
            }
            memory::write::<u8>(player.motor + self.motor_use_gravity as usize, collide);
            memory::write::<u8>(
                player.motor + self.motor_is_flying as usize,
                u8::from(enabled),
            );
            if let Some(vel) = velocity {
                memory::write::<Vec3>(player.motor + self.motor_velocity as usize, vel);
            }
        }
    }

    pub fn clear_skill_cooldowns(&self, player: LocalPlayerPtrs) {
        if player.skill_locator == 0 {
            return;
        }
        for slot_off in self.skill_slots {
            let skill = unsafe { memory::read::<usize>(player.skill_locator + slot_off as usize) };
            if self.alive_or_zero(skill) == 0 {
                continue;
            }
            unsafe {
                memory::write::<f32>(skill + self.skill_recharge_interval as usize, 0.0);
                memory::write::<f32>(skill + self.skill_recharge_stopwatch as usize, 999.0);
            }
        }
    }

    pub fn active_camera(&self, mono: &MonoApi, scratch: &mut Vec<usize>) -> Option<CameraState> {
        let list = mono.static_field_ptr(self.cam_rig_cls, self.cam_rig_instances_field)?;
        unsafe { mono.read_ref_list(list, scratch) };

        for &cam_rig in scratch.iter() {
            if self.alive_or_zero(cam_rig) != 0 {
                let state = unsafe {
                    memory::read::<CameraState>(cam_rig + self.cam_rig_current_state as usize)
                };
                if state.fov > 1.0 {
                    return Some(state);
                }
            }
        }
        None
    }

    pub fn collect_bodies(
        &self,
        mono: &MonoApi,
        local_body: usize,
        cam_pos: Option<Vec3>,
        collect_enemies: bool,
        scratch: &mut Vec<usize>,
        enemies: &mut Vec<EnemyEntity>,
        friendlies: &mut Vec<FriendlyMinion>,
    ) {
        enemies.clear();
        friendlies.clear();
        let Some(list) = mono.static_field_ptr(self.body_cls, self.body_instances_field) else {
            return;
        };
        unsafe { mono.read_ref_list(list, scratch) };

        for &body in scratch.iter() {
            if body == local_body || self.alive_or_zero(body) == 0 {
                continue;
            }

            let team_comp =
                unsafe { memory::read::<usize>(body + self.body_team_component as usize) };
            let is_player_team = team_comp != 0
                && unsafe { memory::read::<i8>(team_comp + self.team_index as usize) }
                    == TEAM_PLAYER;

            let hc = self.alive_or_zero(unsafe {
                memory::read::<usize>(body + self.body_health_component as usize)
            });
            if hc == 0 {
                continue;
            }

            let health = unsafe { memory::read::<f32>(hc + self.hc_health as usize) };
            if health <= 0.0 {
                continue;
            }

            if is_player_team {
                let master = self.alive_or_zero(unsafe {
                    memory::read::<usize>(body + self.body_master as usize)
                });
                let body_object = if master != 0 {
                    unsafe {
                        memory::read::<usize>(master + self.master_resolved_body_instance as usize)
                    }
                } else {
                    0
                };
                friendlies.push(FriendlyMinion {
                    master,
                    body,
                    body_object,
                    health_component: hc,
                });
                continue;
            }

            if !collect_enemies {
                continue;
            }

            let max_health = unsafe { memory::read::<f32>(body + self.body_max_health as usize) };
            let position = unsafe { memory::read::<Vec3>(body + self.body_prev_pos as usize) };
            let distance = cam_pos.map(|c| c.distance(position)).unwrap_or(0.0);

            enemies.push(EnemyEntity {
                position,
                health,
                max_health: max_health.max(health),
                distance,
            });
        }
    }

    pub fn collect_chests(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        self.collect_tracked(mono, self.chest_type_obj, Some(self.chest_is_opened), cam_pos, scratch, out);
    }

    pub fn collect_printers(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        self.collect_tracked(mono, self.shop_type_obj, Some(self.shop_purchased), cam_pos, scratch, out);
    }

    pub fn collect_scrappers(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        self.collect_tracked(mono, self.scrapper_type_obj, None, cam_pos, scratch, out);
    }

    pub fn collect_barrels(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        self.collect_tracked(mono, self.barrel_type_obj, Some(self.barrel_opened), cam_pos, scratch, out);
    }

    pub fn collect_items(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        self.collect_tracked(mono, self.pickup_type_obj, Some(self.pickup_consumed), cam_pos, scratch, out);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn collect_purchaseables(
        &self,
        mono: &MonoApi,
        cam_pos: Vec3,
        need_drones: bool,
        need_shrines: bool,
        need_lunar: bool,
        scratch: &mut Vec<usize>,
        drones: &mut Vec<WorldMarker>,
        shrines: &mut Vec<WorldMarker>,
        lunar: &mut Vec<WorldMarker>,
    ) {
        drones.clear();
        shrines.clear();
        lunar.clear();
        if (!need_drones && !need_shrines && !need_lunar)
            || !self.read_tracker_list(mono, self.purchase_type_obj, scratch)
        {
            return;
        }
        for &pi in scratch.iter() {
            if self.alive_or_zero(pi) == 0 {
                continue;
            }
            if unsafe { memory::read::<u8>(pi + self.purchase_available as usize) } == 0 {
                continue;
            }
            let cost_type = unsafe { memory::read::<i32>(pi + self.purchase_cost_type as usize) };
            let is_lunar = cost_type == COST_LUNAR_COIN;
            let is_drone =
                unsafe { memory::read::<u8>(pi + self.purchase_is_drone as usize) } != 0;
            let is_shrine =
                unsafe { memory::read::<u8>(pi + self.purchase_is_shrine as usize) } != 0;

            let want_lunar = need_lunar && is_lunar;
            let want_drone = need_drones && is_drone;
            let want_shrine = need_shrines && is_shrine && !want_lunar;

            if !want_lunar && !want_drone && !want_shrine {
                continue;
            }
            let Some(position) = self.component_position(mono, pi) else {
                continue;
            };
            let marker = WorldMarker {
                position,
                distance: cam_pos.distance(position),
            };
            if want_lunar {
                lunar.push(marker);
            } else if want_drone {
                drones.push(marker);
            } else if want_shrine {
                shrines.push(marker);
            }
        }
    }

    pub fn collect_teleporter(&self, mono: &MonoApi, cam_pos: Vec3) -> Option<WorldMarker> {
        let tp = mono.static_field_ptr(self.tp_cls, self.tp_instance_field)?;
        if self.alive_or_zero(tp) == 0 {
            return None;
        }
        let position = self.component_position(mono, tp)?;
        Some(WorldMarker {
            position,
            distance: cam_pos.distance(position),
        })
    }

    fn collect_tracked(
        &self,
        mono: &MonoApi,
        type_obj: *mut MonoObject,
        skip_flag_offset: Option<u32>,
        cam_pos: Vec3,
        scratch: &mut Vec<usize>,
        out: &mut Vec<WorldMarker>,
    ) {
        out.clear();
        if !self.read_tracker_list(mono, type_obj, scratch) {
            return;
        }
        for &comp in scratch.iter() {
            if self.alive_or_zero(comp) == 0 {
                continue;
            }
            if let Some(off) = skip_flag_offset
                && unsafe { memory::read::<u8>(comp + off as usize) } != 0
            {
                continue;
            }
            if let Some(position) = self.component_position(mono, comp) {
                out.push(WorldMarker {
                    position,
                    distance: cam_pos.distance(position),
                });
            }
        }
    }

    fn read_tracker_list(
        &self,
        mono: &MonoApi,
        type_obj: *mut MonoObject,
        scratch: &mut Vec<usize>,
    ) -> bool {
        scratch.clear();
        let Some(dict) = mono.static_field_ptr(self.tracker_cls, self.tracker_lists_field) else {
            return false;
        };
        let Some(dict_cls) = mono.object_class(dict as *mut MonoObject) else {
            return false;
        };
        let (Some(contains_key), Some(get_item)) = (
            mono.find_method(dict_cls, "ContainsKey", 1),
            mono.find_method(dict_cls, "get_Item", 1),
        ) else {
            return false;
        };

        let mut args = [type_obj as *mut c_void];
        let has_key = unsafe {
            mono.invoke(contains_key, dict as *mut c_void, args.as_mut_ptr())
                .and_then(|boxed| mono.unbox::<u8>(boxed))
                .unwrap_or(0)
        };
        if has_key == 0 {
            return false;
        }

        let Some(list_obj) =
            (unsafe { mono.invoke(get_item, dict as *mut c_void, args.as_mut_ptr()) })
        else {
            return false;
        };

        unsafe { mono.read_ref_list(list_obj as usize, scratch) };
        true
    }

    fn component_position(&self, mono: &MonoApi, component: usize) -> Option<Vec3> {
        let transform = unsafe {
            mono.invoke(
                self.component_get_transform,
                component as *mut c_void,
                std::ptr::null_mut(),
            )
        }?;

        let mut pos = Vec3::default();
        let mut args = [(&mut pos as *mut Vec3).cast::<c_void>()];
        let ok = unsafe {
            mono.invoke_void(
                self.transform_get_position_injected,
                transform.cast(),
                args.as_mut_ptr(),
            )
        };
        ok.then_some(pos)
    }
}

