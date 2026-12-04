//! RagdollScript - Physics/Death system
//! Ported from Assembly-CSharp.dll (Yandere Simulator)

use crate::enums::*;
use crate::student_script::StudentScript;
use crate::yandere_script::YandereScript;

/// RagdollScript - Handles ragdoll physics for dead/dismembered students (engine-agnostic data)
#[derive(Debug, Clone)]
pub struct RagdollScript {
    // Animation names
    pub lift_anim: String,
    pub idle_anim: String,
    pub walk_anim: String,
    pub run_anim: String,
    
    // State
    pub update_next_frame: bool,
    pub ragdoll_entity_ids: Vec<usize>,
    pub bloodiness: f32,
    
    // Body part entity IDs (for ECS/engine to resolve)
    pub pelvis_entity: Option<usize>,
    pub spine_entity: Option<usize>,
    pub left_arm_entity: Option<usize>,
    pub right_arm_entity: Option<usize>,
    pub left_leg_entity: Option<usize>,
    pub right_leg_entity: Option<usize>,
    pub neck_entity: Option<usize>,
    pub head_entity: Option<usize>,
    pub left_hand_entity: Option<usize>,
    pub right_hand_entity: Option<usize>,
    pub left_foot_entity: Option<usize>,
    pub right_foot_entity: Option<usize>,
    pub left_fingers_entity: Option<usize>,
    pub right_fingers_entity: Option<usize>,
    pub left_toes_entity: Option<usize>,
    pub right_toes_entity: Option<usize>,
    pub left_thumb_entity: Option<usize>,
    pub right_thumb_entity: Option<usize>,
    pub left_index_entity: Option<usize>,
    pub right_index_entity: Option<usize>,
    pub left_middle_entity: Option<usize>,
    pub right_middle_entity: Option<usize>,
    pub left_ring_entity: Option<usize>,
    pub right_ring_entity: Option<usize>,
    pub left_pinky_entity: Option<usize>,
    pub right_pinky_entity: Option<usize>,
    
    // Student reference (by ID)
    pub student_id: Option<usize>,
    
    // Yandere reference (by ID)
    pub yandere_id: Option<usize>,
    
    // State flags
    pub falling: bool,
    pub dismembered: bool,
    pub removed: bool,
    pub destroyed: bool,
    
    // Blood/particle effects entity IDs
    pub blood_particles_entity: Option<usize>,
    pub blood_decal_entity: Option<usize>,
    
    // Audio entity IDs
    pub impact_audio_entity: Option<usize>,
    pub dismember_audio_entity: Option<usize>,
    
    // Timers
    pub fall_timer: f32,
    pub removal_timer: f32,
    pub destroy_timer: f32,
}

impl RagdollScript {
    /// Creates a new RagdollScript with default values
    pub fn new() -> Self {
        Self {
            lift_anim: String::new(),
            idle_anim: String::new(),
            walk_anim: String::new(),
            run_anim: String::new(),
            update_next_frame: false,
            ragdoll_entity_ids: Vec::new(),
            bloodiness: 0.0,
            pelvis_entity: None,
            spine_entity: None,
            left_arm_entity: None,
            right_arm_entity: None,
            left_leg_entity: None,
            right_leg_entity: None,
            neck_entity: None,
            head_entity: None,
            left_hand_entity: None,
            right_hand_entity: None,
            left_foot_entity: None,
            right_foot_entity: None,
            left_fingers_entity: None,
            right_fingers_entity: None,
            left_toes_entity: None,
            right_toes_entity: None,
            left_thumb_entity: None,
            right_thumb_entity: None,
            left_index_entity: None,
            right_index_entity: None,
            left_middle_entity: None,
            right_middle_entity: None,
            left_ring_entity: None,
            right_ring_entity: None,
            left_pinky_entity: None,
            right_pinky_entity: None,
            student_id: None,
            yandere_id: None,
            falling: false,
            dismembered: false,
            removed: false,
            destroyed: false,
            blood_particles_entity: None,
            blood_decal_entity: None,
            impact_audio_entity: None,
            dismember_audio_entity: None,
            fall_timer: 0.0,
            removal_timer: 0.0,
            destroy_timer: 0.0,
        }
    }
    
    /// Initializes the ragdoll with student reference
    pub fn initialize(&mut self, student_id: usize, yandere_id: usize) {
        self.student_id = Some(student_id);
        self.yandere_id = Some(yandere_id);
    }
    
    /// Marks the student as falling (become a ragdoll)
    pub fn fall(&mut self) {
        if self.falling {
            return;
        }
        
        self.falling = true;
        self.fall_timer = 0.0;
        self.update_next_frame = true;
    }
    
    /// Quick dismember - instantly removes limbs
    pub fn quick_dismember(&mut self) {
        self.dismembered = true;
        self.remove_limbs();
        self.spawn_blood_effects();
    }
    
    /// Full dismember with physics
    pub fn dismember(&mut self) {
        self.dismembered = true;
        self.spawn_blood_effects();
    }
    
    /// Removes the ragdoll from the scene
    pub fn remove(&mut self) {
        self.removed = true;
        self.removal_timer = 0.0;
    }
    
    /// Destroys all rigidbodies
    pub fn destroy_rigidbodies(&mut self) {
        self.destroyed = true;
        self.destroy_timer = 0.0;
    }
    
    /// Spawns blood particle effects
    fn spawn_blood_effects(&mut self) {
        self.bloodiness = 100.0;
    }
    
    /// Updates the ragdoll state
    pub fn update(&mut self, delta_time: f32) {
        if !self.falling {
            return;
        }
        
        self.fall_timer += delta_time;
        
        if self.update_next_frame {
            self.update_next_frame = false;
        }
        
        // Check if ragdoll has settled (engine would check actual physics)
        if self.fall_timer > 5.0 && self.is_settled() {
            self.remove();
        }
        
        if self.removed {
            self.removal_timer += delta_time;
            if self.removal_timer > 10.0 {
                self.destroy_rigidbodies();
            }
        }
        
        if self.destroyed {
            self.destroy_timer += delta_time;
        }
    }
    
    /// Checks if the ragdoll has settled (engine would check actual physics)
    fn is_settled(&self) -> bool {
        self.fall_timer > 5.0
    }
    
    /// Removes all limbs from the ragdoll
    fn remove_limbs(&mut self) {
        let limbs = [
            &mut self.left_arm_entity,
            &mut self.right_arm_entity,
            &mut self.left_leg_entity,
            &mut self.right_leg_entity,
            &mut self.left_hand_entity,
            &mut self.right_hand_entity,
            &mut self.left_foot_entity,
            &mut self.right_foot_entity,
        ];
        
        for limb in limbs {
            *limb = None;
        }
    }
    
    /// Gets the current bloodiness level
    pub fn get_bloodiness(&self) -> f32 {
        self.bloodiness
    }
    
    /// Sets bloodiness level
    pub fn set_bloodiness(&mut self, value: f32) {
        self.bloodiness = value.clamp(0.0, 100.0);
    }
}

impl Default for RagdollScript {
    fn default() -> Self {
        Self::new()
    }
}
