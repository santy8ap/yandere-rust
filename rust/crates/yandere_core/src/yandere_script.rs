//! Port of `YandereScript` — the main player controller.
//!
//! The original is a massive `MonoBehaviour` (938 fields, 154 methods) that
//! handles everything about the player: movement, camera, sanity, bloodiness,
//! inventory, combat, social interactions, easter eggs, and more.
//! This port splits the logic into engine-agnostic systems while keeping
//! the same field names and behavior where possible.

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType, StudentActionType};
use crate::globals::{game_globals, student_globals};
use crate::sim::reputation::{Reputation, Standing};
use crate::sim::awareness::{Awareness, AwarenessState, AwarenessTuning, Conduct, Stimulus};
use crate::student_json::StudentJson;
use crate::student_script::StudentScript;

/// YandereScript — the player character (Ayano Aishi).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct YandereScript {
    // ===== Identity =====
    pub student_id: usize,
    pub name: String,
    pub persona: PersonaType,

    // ===== Core Stats =====
    pub sanity: f32,
    pub bloodiness: f32,
    pub health: f32,
    pub stress: f32,
    pub reputation: Reputation,

    // ===== School Stats =====
    pub grade: i32,
    pub class: i32,
    pub seat: i32,
    pub club: ClubType,
    pub club_leader: bool,
    pub panties_equipped: i32,
    pub money: f32,

    // ===== Movement =====
    pub walk_speed: f32,
    pub run_speed: f32,
    pub crouch_speed: f32,
    pub crawl_speed: f32,
    pub is_running: bool,
    pub is_crouching: bool,
    pub is_crawling: bool,
    pub can_move: bool,

    // ===== Camera =====
    pub camera_distance: f32,
    pub camera_height: f32,
    pub camera_angle: f32,
    pub is_shoulder_camera: bool,
    pub shoulder_camera_timer: f32,

    // ===== Sanity System =====
    pub sanity_base: f32,
    pub sanity_decay_rate: f32,
    pub sanity_recovery_rate: f32,
    pub sanity_critical_threshold: f32,
    pub is_insane: bool,

    // ===== Bloodiness System =====
    pub bloodiness_base: f32,
    pub bloodiness_decay_rate: f32,
    pub bloody_uniform: bool,
    pub bloody_weapon: bool,

    // ===== Inventory =====
    pub current_item: Option<String>,
    pub inventory: Vec<String>,
    pub max_inventory_slots: usize,
    pub equipped_weapon: Option<String>,
    pub concealed_weapon: bool,

    // ===== Combat =====
    pub attack_power: f32,
    pub strength: i32,
    pub numbness: i32,
    pub kills_today: i32,
    pub kills_total: i32,
    pub is_attacking: bool,
    pub attack_timer: f32,
    pub struggle_timer: f32,
    pub can_struggle: bool,
    pub tranq_timer: f32,
    pub is_tranquilized: bool,

    // ===== Timers =====
    pub cinematic_timer: f32,
    pub sneak_shot_timer: f32,
    pub clothing_timer: f32,
    pub immunity_timer: f32,
    pub break_up_timer: f32,
    pub falcon_timer: f32,
    pub falcon_punch_timer: f32,
    pub falcon_windup_timer: f32,

    // ===== State Flags =====
    pub at_school: bool,
    pub attacked: bool,
    pub can_cloak: bool,
    pub can_tranq: bool,
    pub witch_mode: bool,
    pub falcon_mode: bool,
    pub falcon_punch: bool,
    pub falcon_windup: bool,
    pub new_falcon_punch: bool,
    pub horror_mode: bool,
    pub pose_mode: bool,
    pub in_cinematic: bool,
    pub in_pose_mode: bool,

    // ===== Social =====
    pub complimented_today: Vec<usize>,
    pub gossiped_today: Vec<usize>,
    pub favors_today: Vec<usize>,
    pub followers: Vec<usize>,

    // ===== Visual Effects =====
    pub bloody_screen_intensity: f32,
    pub sanity_blur_intensity: f32,
    pub heartbeat_sound_timer: f32,
    pub rain_intensity: f32,

    // ===== Easter Eggs =====
    pub falcon_speed: f32,
    pub falcon_punch_active: bool,
    pub falcon_windup_active: bool,
    pub new_falcon_punch_active: bool,

    // ===== References =====
    pub student_manager: Option<usize>,
    pub club_manager: Option<usize>,
    pub notification_manager: Option<usize>,
    pub yandere_vision: Option<usize>,
}

impl YandereScript {
    /// Create a new YandereScript with default values matching the original.
    pub fn new() -> Self {
        Self {
            student_id: 0,
            name: "Ayano Aishi".to_string(),
            persona: PersonaType::None,

            sanity: 100.0,
            bloodiness: 0.0,
            health: 100.0,
            stress: 0.0,
            reputation: Reputation::new(0.0),

            grade: 2,
            class: 21,
            seat: 13,
            club: ClubType::None,
            club_leader: false,
            panties_equipped: 0,
            money: 100.0,

            walk_speed: 4.0,
            run_speed: 7.2,
            crouch_speed: 1.5,
            crawl_speed: 0.8,
            is_running: false,
            is_crouching: false,
            is_crawling: false,
            can_move: true,

            camera_distance: 3.0,
            camera_height: 1.5,
            camera_angle: 0.0,
            is_shoulder_camera: false,
            shoulder_camera_timer: 0.0,

            sanity_base: 100.0,
            sanity_decay_rate: 5.0,
            sanity_recovery_rate: 2.0,
            sanity_critical_threshold: 33.33,
            is_insane: false,

            bloodiness_base: 0.0,
            bloodiness_decay_rate: 10.0,
            bloody_uniform: false,
            bloody_weapon: false,

            current_item: None,
            inventory: Vec::new(),
            max_inventory_slots: 10,
            equipped_weapon: None,
            concealed_weapon: false,

            attack_power: 1.0,
            strength: 1,
            numbness: 0,
            kills_today: 0,
            kills_total: 0,
            is_attacking: false,
            attack_timer: 0.0,
            struggle_timer: 0.0,
            can_struggle: false,
            tranq_timer: 0.0,
            is_tranquilized: false,

            cinematic_timer: 0.0,
            sneak_shot_timer: 0.0,
            clothing_timer: 0.0,
            immunity_timer: 0.0,
            break_up_timer: 0.0,
            falcon_timer: 0.0,
            falcon_punch_timer: 0.0,
            falcon_windup_timer: 0.0,

            at_school: true,
            attacked: false,
            can_cloak: false,
            can_tranq: false,
            witch_mode: false,
            falcon_mode: false,
            falcon_punch: false,
            falcon_windup: false,
            new_falcon_punch: false,
            horror_mode: false,
            pose_mode: false,
            in_cinematic: false,
            in_pose_mode: false,

            complimented_today: Vec::new(),
            gossiped_today: Vec::new(),
            favors_today: Vec::new(),
            followers: Vec::new(),

            bloody_screen_intensity: 0.0,
            sanity_blur_intensity: 0.0,
            heartbeat_sound_timer: 0.0,
            rain_intensity: 0.0,

            falcon_speed: 10.0,
            falcon_punch_active: false,
            falcon_windup_active: false,
            new_falcon_punch_active: false,

            student_manager: None,
            club_manager: None,
            notification_manager: None,
            yandere_vision: None,
        }
    }

    // ===== Sanity System =====

    /// Update sanity based on current state (called per frame).
    pub fn update_sanity(&mut self, dt: f32, is_bloody: bool, is_armed: bool) {
        if self.witch_mode || self.falcon_mode {
            self.sanity = 100.0;
            return;
        }

        let decay = if is_bloody { 1.0 } else { 0.0 }
            + if is_armed { 0.5 } else { 0.0 };

        if decay > 0.0 {
            self.sanity -= self.sanity_decay_rate * decay * dt;
        } else {
            self.sanity += self.sanity_recovery_rate * dt;
        }

        self.sanity = self.sanity.clamp(0.0, 100.0);
        self.is_insane = self.sanity <= self.sanity_critical_threshold;
    }

    /// Instant sanity loss (e.g., from killing).
    pub fn lose_sanity(&mut self, amount: f32) {
        if self.witch_mode || self.falcon_mode {
            return;
        }
        self.sanity = (self.sanity - amount).max(0.0);
        self.is_insane = self.sanity <= self.sanity_critical_threshold;
    }

    /// Restore sanity (e.g., from laughing, reading manga).
    pub fn restore_sanity(&mut self, amount: f32) {
        self.sanity = (self.sanity + amount).min(100.0);
        self.is_insane = self.sanity <= self.sanity_critical_threshold;
    }

    // ===== Bloodiness System =====

    /// Update bloodiness decay.
    pub fn update_bloodiness(&mut self, dt: f32, is_washing: bool) {
        if is_washing {
            self.bloodiness -= self.bloodiness_decay_rate * dt;
        }
        self.bloodiness = self.bloodiness.clamp(0.0, 100.0);
        self.bloody_uniform = self.bloodiness > 20.0;
    }

    /// Add bloodiness (from killing, carrying corpse).
    pub fn add_bloodiness(&mut self, amount: f32) {
        self.bloodiness = (self.bloodiness + amount).min(100.0);
        self.bloody_uniform = true;
        self.bloody_weapon = true;
    }

    /// Wash off blood (at water source).
    pub fn wash_blood(&mut self) {
        self.bloodiness = 0.0;
        self.bloody_uniform = false;
        self.bloody_weapon = false;
    }

    // ===== Visual Effects =====

    /// Update visual effects based on sanity/bloodiness.
    pub fn update_visual_effects(&mut self, dt: f32) {
        self.bloody_screen_intensity = (self.bloodiness / 100.0).min(1.0);

        if self.sanity < 50.0 {
            self.sanity_blur_intensity = (50.0 - self.sanity) / 50.0;
        } else {
            self.sanity_blur_intensity = 0.0;
        }

        if self.sanity < 33.33 && !self.is_insane {
            self.heartbeat_sound_timer += dt;
            if self.heartbeat_sound_timer >= 1.0 {
                self.heartbeat_sound_timer = 0.0;
            }
        }

        if self.rain_intensity > 0.0 {
            self.rain_intensity = (self.rain_intensity - dt * 0.1).max(0.0);
        }
    }

    // ===== Movement =====

    /// Get current move speed based on state.
    pub fn get_move_speed(&self) -> f32 {
        if self.is_crawling {
            self.crawl_speed
        } else if self.is_crouching {
            self.crouch_speed
        } else if self.is_running {
            self.run_speed
        } else {
            self.walk_speed
        }
    }

    /// Set movement state.
    pub fn set_movement_state(&mut self, running: bool, crouching: bool, crawling: bool) {
        self.is_running = running && !crouching && !crawling;
        self.is_crouching = crouching && !crawling;
        self.is_crawling = crawling;
    }

    // ===== Camera =====

    /// Toggle shoulder camera (T key in original).
    pub fn toggle_shoulder_camera(&mut self) {
        self.is_shoulder_camera = !self.is_shoulder_camera;
        self.shoulder_camera_timer = 0.0;
    }

    /// Update shoulder camera smoothing.
    pub fn update_shoulder_camera(&mut self, dt: f32) {
        if self.is_shoulder_camera {
            self.shoulder_camera_timer = (self.shoulder_camera_timer + dt).min(0.5);
        } else {
            self.shoulder_camera_timer = (self.shoulder_camera_timer - dt).max(0.0);
        }
    }

    // ===== Inventory =====

    /// Pick up an item.
    pub fn pick_up(&mut self, item_name: &str) -> bool {
        if self.inventory.len() >= self.max_inventory_slots {
            return false;
        }
        self.inventory.push(item_name.to_string());
        self.current_item = Some(item_name.to_string());
        true
    }

    /// Drop current item.
    pub fn drop_item(&mut self) -> Option<String> {
        self.current_item.take()
    }

    /// Equip a weapon.
    pub fn equip_weapon(&mut self, weapon_name: &str) -> bool {
        if self.inventory.contains(&weapon_name.to_string()) {
            self.equipped_weapon = Some(weapon_name.to_string());
            self.current_item = Some(weapon_name.to_string());
            true
        } else {
            false
        }
    }

    /// Unequip weapon.
    pub fn unequip_weapon(&mut self) {
        self.equipped_weapon = None;
        self.current_item = None;
    }

    /// Toggle weapon concealment.
    pub fn toggle_concealment(&mut self) {
        self.concealed_weapon = !self.concealed_weapon;
    }

    /// Check if currently armed (visible weapon).
    pub fn is_armed(&self) -> bool {
        self.equipped_weapon.is_some() && !self.concealed_weapon
    }

    /// Check if carrying suspicious item.
    pub fn is_carrying_suspicious(&self) -> bool {
        self.current_item.is_some()
    }

    // ===== Combat =====

    /// Start an attack.
    pub fn start_attack(&mut self) {
        if self.can_move && !self.is_attacking {
            self.is_attacking = true;
            self.attack_timer = 1.0;
            self.can_move = false;
        }
    }

    /// Update attack timer.
    pub fn update_attack(&mut self, dt: f32) -> bool {
        if self.is_attacking {
            self.attack_timer -= dt;
            if self.attack_timer <= 0.0 {
                self.is_attacking = false;
                self.can_move = true;
                return true;
            }
        }
        false
    }

    /// Kill a student (instant kill).
    pub fn kill(&mut self, victim_id: usize) -> bool {
        if self.equipped_weapon.is_none() {
            return false;
        }

        self.kills_today += 1;
        self.kills_total += 1;
        self.add_bloodiness(50.0);
        self.lose_sanity(20.0);
        self.reputation.apply(-10.0);
        true
    }

    /// Struggle when grabbed.
    pub fn struggle(&mut self, dt: f32) -> bool {
        if self.can_struggle && !self.is_tranquilized {
            self.struggle_timer += dt * self.strength as f32 * 0.5;
            if self.struggle_timer >= 10.0 {
                self.struggle_timer = 0.0;
                self.can_struggle = false;
                return true;
            }
        }
        false
    }

    /// Get tranquilized.
    pub fn tranquilize(&mut self) {
        self.is_tranquilized = true;
        self.tranq_timer = 30.0;
        self.can_move = false;
        self.is_attacking = false;
    }

    /// Update tranquilizer timer.
    pub fn update_tranq(&mut self, dt: f32) {
        if self.is_tranquilized {
            self.tranq_timer -= dt;
            if self.tranq_timer <= 0.0 {
                self.is_tranquilized = false;
                self.can_move = true;
            }
        }
    }

    // ===== Sanity Actions =====

    /// Laugh maniacally (restores sanity, increases stress).
    pub fn laugh(&mut self) {
        if self.is_insane {
            self.restore_sanity(10.0);
            self.stress += 5.0;
        }
    }

    /// Read manga (restores sanity).
    pub fn read_manga(&mut self) {
        self.restore_sanity(5.0);
    }

    /// Take photo (for info-chan tasks).
    pub fn take_photo(&mut self, _target_id: usize) -> bool {
        true
    }

    // ===== Social =====

    /// Compliment a student.
    pub fn compliment(&mut self, student_id: usize) -> bool {
        if self.complimented_today.contains(&student_id) {
            return false;
        }
        self.complimented_today.push(student_id);
        true
    }

    /// Gossip with a student.
    pub fn gossip(&mut self, student_id: usize, _topic_id: u32) -> bool {
        if self.gossiped_today.contains(&student_id) {
            return false;
        }
        self.gossiped_today.push(student_id);
        true
    }

    /// Ask a favor.
    pub fn ask_favor(&mut self, student_id: usize) -> bool {
        if self.favors_today.contains(&student_id) {
            return false;
        }
        self.favors_today.push(student_id);
        true
    }

    /// Ask student to follow.
    pub fn ask_follow(&mut self, student_id: usize) -> bool {
        if !self.followers.contains(&student_id) {
            self.followers.push(student_id);
            true
        } else {
            false
        }
    }

    /// Dismiss follower.
    pub fn dismiss_follower(&mut self, student_id: usize) {
        self.followers.retain(|&id| id != student_id);
    }

    // ===== Timers =====

    /// Update all timers.
    pub fn update_timers(&mut self, dt: f32) {
        if self.cinematic_timer > 0.0 {
            self.cinematic_timer -= dt;
            if self.cinematic_timer <= 0.0 {
                self.in_cinematic = false;
            }
        }

        if self.sneak_shot_timer > 0.0 {
            self.sneak_shot_timer -= dt;
        }

        if self.clothing_timer > 0.0 {
            self.clothing_timer -= dt;
        }

        if self.immunity_timer > 0.0 {
            self.immunity_timer -= dt;
            self.attacked = false;
        }

        if self.break_up_timer > 0.0 {
            self.break_up_timer -= dt;
        }

        if self.falcon_timer > 0.0 {
            self.falcon_timer -= dt;
            if self.falcon_timer <= 0.0 {
                self.falcon_mode = false;
            }
        }

        if self.falcon_punch_timer > 0.0 {
            self.falcon_punch_timer -= dt;
            self.falcon_punch_active = false;
        }

        if self.falcon_windup_timer > 0.0 {
            self.falcon_windup_timer -= dt;
            self.falcon_windup_active = false;
        }

        self.update_tranq(dt);
    }

    // ===== Easter Eggs =====

    /// Activate Falcon mode (Easter egg).
    pub fn activate_falcon_mode(&mut self) {
        self.falcon_mode = true;
        self.falcon_timer = 60.0;
        self.falcon_speed = 20.0;
        self.run_speed = self.falcon_speed;
    }

    /// Falcon punch windup.
    pub fn falcon_punch_windup(&mut self) {
        if self.falcon_mode && !self.falcon_windup_active {
            self.falcon_windup_active = true;
            self.falcon_windup_timer = 2.0;
        }
    }

    /// Execute falcon punch.
    pub fn falcon_punch(&mut self) {
        if self.falcon_mode && self.falcon_windup_active {
            self.falcon_punch_active = true;
            self.falcon_punch_timer = 1.0;
            self.falcon_windup_active = false;
        }
    }

    /// Activate Witch mode.
    pub fn activate_witch_mode(&mut self) {
        self.witch_mode = !self.witch_mode;
        if self.witch_mode {
            self.sanity = 100.0;
            self.run_speed = 15.0;
        } else {
            self.run_speed = 7.2;
        }
    }

    /// Activate Horror mode.
    pub fn activate_horror_mode(&mut self) {
        self.horror_mode = !self.horror_mode;
    }

    /// Toggle pose mode.
    pub fn toggle_pose_mode(&mut self) {
        self.pose_mode = !self.pose_mode;
        self.in_pose_mode = self.pose_mode;
        self.can_move = !self.pose_mode;
    }

    // ===== Daily Reset =====

    /// Reset daily counters (called at start of new day).
    pub fn reset_daily(&mut self) {
        self.kills_today = 0;
        self.complimented_today.clear();
        self.gossiped_today.clear();
        self.favors_today.clear();
        self.bloodiness = 0.0;
        self.bloody_uniform = false;
        self.bloody_weapon = false;
        self.stress = 0.0;
    }

    // ===== Helpers =====

    /// Check if player can perform an action.
    pub fn can_act(&self) -> bool {
        self.can_move
            && !self.is_attacking
            && !self.is_tranquilized
            && !self.in_cinematic
            && !self.in_pose_mode
    }

    /// Get current reputation standing.
    pub fn reputation_standing(&self) -> Standing {
        self.reputation.standing()
    }

    /// Apply reputation change.
    pub fn change_reputation(&mut self, delta: f32) {
        self.reputation.apply(delta);
    }

    /// Add money.
    pub fn add_money(&mut self, amount: f32) {
        self.money += amount;
    }

    /// Spend money.
    pub fn spend_money(&mut self, amount: f32) -> bool {
        if self.money >= amount {
            self.money -= amount;
            true
        } else {
            false
        }
    }
    
    /// Apply a stat bonus from club benefits or other sources.
    pub fn apply_stat_bonus(&mut self, stat: &str, bonus: f32) {
        match stat {
            "cooking_speed" => { /* Apply cooking speed bonus */ }
            "stamina_recovery" => { /* Apply stamina recovery bonus */ }
            "social_skill" => { /* Apply social skill bonus */ }
            "acting_ability" => { /* Apply acting ability bonus */ }
            "sanity_drain_reduction" => { self.sanity_decay_rate *= 1.0 - bonus.min(0.9); }
            "ritual_power" => { /* Apply ritual power bonus */ }
            "creativity" => { /* Apply creativity bonus */ }
            "painting_speed" => { /* Apply painting speed bonus */ }
            "rhythm" => { /* Apply rhythm bonus */ }
            "charisma" => { /* Apply charisma bonus */ }
            "strength" => { self.strength = (self.strength as f32 * bonus) as i32; }
            "speed" => { self.run_speed *= bonus; self.walk_speed *= bonus; }
            "block_chance" => { /* Apply block chance bonus */ }
            "photo_quality" => { /* Apply photo quality bonus */ }
            "stealth" => { /* Apply stealth bonus */ }
            "intelligence" => { /* Apply intelligence bonus */ }
            "chemistry_skill" => { /* Apply chemistry skill bonus */ }
            "stamina" => { /* Apply stamina bonus */ }
            "run_speed" => { self.run_speed *= bonus; }
            "throw_distance" => { /* Apply throw distance bonus */ }
            "plant_knowledge" => { /* Apply plant knowledge bonus */ }
            "herb_finding" => { /* Apply herb finding bonus */ }
            "reaction_time" => { /* Apply reaction time bonus */ }
            "strategy" => { /* Apply strategy bonus */ }
            _ => { /* Unknown stat, could log warning */ }
        }
    }
    
    /// Remove a stat bonus.
    pub fn remove_stat_bonus(&mut self, stat: &str, bonus: f32) {
        match stat {
            "sanity_drain_reduction" => { self.sanity_decay_rate /= 1.0 - bonus.min(0.9); }
            "strength" => { self.strength = (self.strength as f32 / bonus) as i32; }
            "speed" => { self.run_speed /= bonus; self.walk_speed /= bonus; }
            "run_speed" => { self.run_speed /= bonus; }
            _ => { /* Unknown stat */ }
        }
    }
    
    /// Unlock an ability.
    pub fn unlock_ability(&mut self, ability: &str) {
        match ability {
            "poison_resistance" => { /* Unlock poison resistance */ }
            "disguise_mastery" => { /* Unlock disguise mastery */ }
            "demon_summoning" => { self.can_cloak = true; }
            "curse_knowledge" => { /* Unlock curse knowledge */ }
            "forgery" => { /* Unlock forgery */ }
            "distraction_performance" => { /* Unlock distraction performance */ }
            "counter_attack" => { /* Unlock counter attack */ }
            "disarm" => { /* Unlock disarm */ }
            "paparazzi" => { /* Unlock paparazzi */ }
            "evidence_photos" => { /* Unlock evidence photos */ }
            "bomb_making" => { /* Unlock bomb making */ }
            "poison_crafting" => { self.can_tranq = true; }
            "sports_uniform" => { /* Unlock sports uniform */ }
            "poison_plant_identification" => { /* Unlock poison plant ID */ }
            "hacking" => { /* Unlock hacking */ }
            "game_exploits" => { /* Unlock game exploits */ }
            "rival_trust" => { /* Unlock rival trust */ }
            "senpai_love" => { /* Unlock senpai love */ }
            _ => { /* Unknown ability */ }
        }
    }
    
    /// Lock an ability (remove it).
    pub fn lock_ability(&mut self, ability: &str) {
        match ability {
            "demon_summoning" => { self.can_cloak = false; }
            "poison_crafting" => { self.can_tranq = false; }
            _ => { /* Unknown ability */ }
        }
    }
    
    /// Add item to inventory.
    pub fn add_item(&mut self, item: &str) {
        if self.inventory.len() < self.max_inventory_slots {
            self.inventory.push(item.to_string());
        }
    }
}
