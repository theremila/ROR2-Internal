use crate::unity::Vec3;

#[derive(Debug, Clone, Copy, Default)]
pub struct BaseStats {
    pub base_damage: f32,
    pub level_damage: f32,
    pub base_move_speed: f32,
    pub level_move_speed: f32,
    pub base_attack_speed: f32,
    pub level_attack_speed: f32,
    pub base_jump_count: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct LocalPlayerPtrs {
    pub master: usize,
    pub body: usize,
    pub body_object: usize,
    pub health_component: usize,
    pub motor: usize,
    pub skill_locator: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct FriendlyMinion {
    pub master: usize,
    pub body: usize,
    pub body_object: usize,
    pub health_component: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct EnemyEntity {
    pub position: Vec3,
    pub health: f32,
    pub max_health: f32,
    pub distance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct WorldMarker {
    pub position: Vec3,
    pub distance: f32,
}
