//! GravurePhotoShootScript - Handles gravure photo shoot mini-game
//! Ported from Assembly-CSharp.dll (Yandere Simulator)

use crate::student_script::StudentScript;

/// GravurePhotoShootScript - Handles gravure photo shoot mini-game (engine-agnostic)
#[derive(Debug, Clone)]
pub struct GravurePhotoShootScript {
    pub student_id: Option<usize>,
    pub camera_entity: Option<usize>,
    pub pose_index: usize,
    pub photo_count: usize,
    pub max_photos: usize,
    pub is_active: bool,
    pub photo_timer: f32,
    pub poses: Vec<String>,
}

impl GravurePhotoShootScript {
    pub fn new() -> Self {
        Self {
            student_id: None,
            camera_entity: None,
            pose_index: 0,
            photo_count: 0,
            max_photos: 10,
            is_active: false,
            photo_timer: 0.0,
            poses: vec![
                "pose_01".to_string(),
                "pose_02".to_string(),
                "pose_03".to_string(),
                "pose_04".to_string(),
                "pose_05".to_string(),
            ],
        }
    }
    
    pub fn initialize(&mut self, student_id: usize) {
        self.student_id = Some(student_id);
        self.is_active = true;
    }
    
    pub fn start_shoot(&mut self) {
        self.is_active = true;
        self.pose_index = 0;
        self.photo_count = 0;
    }
    
    pub fn take_photo(&mut self) -> bool {
        if !self.is_active || self.photo_count >= self.max_photos {
            return false;
        }
        self.photo_count += 1;
        self.next_pose();
        true
    }
    
    fn next_pose(&mut self) {
        self.pose_index = (self.pose_index + 1) % self.poses.len();
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if !self.is_active { return; }
        self.photo_timer += delta_time;
        if self.photo_timer >= 5.0 {
            self.photo_timer = 0.0;
            self.next_pose();
        }
    }
    
    pub fn is_complete(&self) -> bool {
        self.photo_count >= self.max_photos
    }
}

impl Default for GravurePhotoShootScript {
    fn default() -> Self { Self::new() }
}
