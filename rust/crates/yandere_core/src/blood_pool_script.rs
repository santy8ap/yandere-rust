use serde::{Deserialize, Serialize};

// Ported from BloodPoolScript (Assembly-CSharp.dll, token 0x0200011c)
// 17 fields, 5 methods. Evidence: ev_e4b8b7c20b6bf9271748c558e8b330d30649a501b76e3a2482c1247da9181ef6

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BloodPoolScript {
    pub active: bool,
    pub active_blood_pool: bool,
    pub dirty_blood_pool: bool,
    pub pool_amount: f32,
    pub pool_timer: f32,
    pub pool_max: f32,
    pub pool_rate: f32,
    pub pool_dissolve: f32,
    pub pool_spread: f32,
    pub pool_spawn_rate: f32,
    pub pool_spawn_chance: f32,
    pub pool_spawn_time: f32,
    pub pool_remove_time: f32,
    pub pool_remove_rate: f32,
    pub pool_remove_chance: f32,
    pub pool_collide: bool,
    pub pool_clean: bool,
}

impl Default for BloodPoolScript {
    fn default() -> Self {
        Self {
            active: false,
            active_blood_pool: false,
            dirty_blood_pool: false,
            pool_amount: 0.0,
            pool_timer: 0.0,
            pool_max: 100.0,
            pool_rate: 1.0,
            pool_dissolve: 0.5,
            pool_spread: 0.1,
            pool_spawn_rate: 0.1,
            pool_spawn_chance: 0.5,
            pool_spawn_time: 1.0,
            pool_remove_time: 60.0,
            pool_remove_rate: 1.0,
            pool_remove_chance: 0.1,
            pool_collide: true,
            pool_clean: false,
        }
    }
}

impl BloodPoolScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_blood(&mut self, amount: f32) {
        if self.active {
            self.pool_amount = (self.pool_amount + amount).min(self.pool_max);
        }
    }

    pub fn update(&mut self, delta: f32) {
        if !self.active {
            return;
        }
        self.pool_timer += delta;
        if self.pool_timer >= self.pool_spawn_time {
            self.pool_timer = 0.0;
            self.add_blood(self.pool_spawn_rate);
        }
        if self.pool_amount > 0.0 {
            self.pool_amount = (self.pool_amount - self.pool_dissolve * delta).max(0.0);
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty_blood_pool
    }

    pub fn set_dirty(&mut self, dirty: bool) {
        self.dirty_blood_pool = dirty;
    }

    pub fn can_spawn(&self) -> bool {
        self.pool_amount < self.pool_max
    }

    /// Current amount of blood in the pool (`poolAmount` in the original).
    pub fn get_current_pool(&self) -> f32 {
        self.pool_amount
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blood_pool_default_inactive() {
        let pool = BloodPoolScript::new();
        assert!(!pool.active);
        assert_eq!(pool.pool_amount, 0.0);
        assert_eq!(pool.get_current_pool(), 0.0);
    }

    #[test]
    fn blood_pool_add_blood() {
        let mut pool = BloodPoolScript::new();
        pool.active = true;
        pool.add_blood(25.0);
        assert_eq!(pool.get_current_pool(), 25.0);
    }

    #[test]
    fn blood_pool_dissolve_over_time() {
        let mut pool = BloodPoolScript::new();
        pool.active = true;
        pool.pool_amount = 100.0;
        pool.pool_dissolve = 10.0;
        pool.update(1.0);
        assert!((pool.get_current_pool() - 90.0).abs() < f32::EPSILON);
    }

    #[test]
    fn blood_pool_clamp_at_max() {
        let mut pool = BloodPoolScript::new();
        pool.active = true;
        pool.pool_amount = pool.pool_max;
        pool.add_blood(100.0);
        assert_eq!(pool.get_current_pool(), pool.pool_max);
    }

    #[test]
    fn blood_pool_cannot_go_negative() {
        let mut pool = BloodPoolScript::new();
        pool.active = true;
        pool.pool_amount = 1.0;
        pool.pool_dissolve = 1000.0;
        pool.update(1.0);
        assert!((pool.get_current_pool() - 0.0).abs() < f32::EPSILON);
    }
}