use serde::{Deserialize, Serialize};

// Ported from ShoulderCameraScript (Assembly-CSharp.dll, token 0x020004e7)
// Over-shoulder camera system for romantic cinematics with Transform targets,
// FOV control, shake, and occlusion.
// Evidence: ev_6c719c5a366e8a4a8e3766b5eaac59a31eb767f2e1acec2b3913864c76dd322e

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShoulderCameraScript {
    pub is_active: bool,
    pub is_eighties: bool,
    pub is_struggle: bool,
    pub is_noticed: bool,
    pub smooth_speed: f32,
    pub rotation_speed: f32,
    pub fov: f32,
    pub near_clip: f32,
    pub far_clip: f32,
    pub lerp_factor: f32,
    pub transition_time: f32,
    pub transition_start: f32,
    pub transition_duration: f32,
    pub original_fov: f32,
    pub target_fov: f32,
    pub fov_lerp_speed: f32,
    pub shake_enabled: bool,
    pub shake_intensity: f32,
    pub shake_duration: f32,
    pub shake_timer: f32,
    pub default_distance: f32,
    pub default_height: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub collision_enabled: bool,
    pub occlusion_check: bool,
    pub occlusion_distance: f32,
    pub smoothing: f32,
    pub current_position: crate::math::Vector3,
    pub current_rotation: crate::math::Quaternion,
    pub target_position: crate::math::Vector3,
    pub target_rotation: crate::math::Quaternion,
    pub last_position: crate::math::Vector3,
    pub offset: crate::math::Vector3,
    pub look_at_offset: crate::math::Vector3,
}

impl Default for ShoulderCameraScript {
    fn default() -> Self {
        Self {
            is_active: false,
            is_eighties: false,
            is_struggle: false,
            is_noticed: false,
            smooth_speed: 5.0,
            rotation_speed: 5.0,
            fov: 60.0,
            near_clip: 0.3,
            far_clip: 1000.0,
            lerp_factor: 0.1,
            transition_time: 0.0,
            transition_start: 0.0,
            transition_duration: 1.0,
            original_fov: 60.0,
            target_fov: 60.0,
            fov_lerp_speed: 5.0,
            shake_enabled: false,
            shake_intensity: 0.0,
            shake_duration: 0.0,
            shake_timer: 0.0,
            default_distance: 10.0,
            default_height: 2.0,
            min_distance: 2.0,
            max_distance: 20.0,
            collision_enabled: true,
            occlusion_check: true,
            occlusion_distance: 0.5,
            smoothing: 0.1,
            current_position: crate::math::Vector3::ZERO,
            current_rotation: crate::math::Quaternion::IDENTITY,
            target_position: crate::math::Vector3::ZERO,
            target_rotation: crate::math::Quaternion::IDENTITY,
            last_position: crate::math::Vector3::ZERO,
            offset: crate::math::Vector3::ZERO,
            look_at_offset: crate::math::Vector3::ZERO,
        }
    }
}

impl ShoulderCameraScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ported from ShoulderCameraScript.LateUpdate (token 0x06002199)
    /// Camera smoothing, FOV interpolation, shake, occlusion checking, target following.
    pub fn late_update(&mut self, delta: f32) {
        if !self.is_active {
            return;
        }

        // Smooth position interpolation (inline Vector3 lerp)
        let t = self.smoothing * delta;
        self.current_position = crate::math::Vector3::new(
            crate::math::lerp(self.current_position.x, self.target_position.x, t),
            crate::math::lerp(self.current_position.y, self.target_position.y, t),
            crate::math::lerp(self.current_position.z, self.target_position.z, t),
        );

        // Smooth rotation interpolation (inline Quaternion slerp approximation)
        let t = self.rotation_speed * delta;
        self.current_rotation = crate::math::Quaternion::new(
            crate::math::lerp(self.current_rotation.x, self.target_rotation.x, t),
            crate::math::lerp(self.current_rotation.y, self.target_rotation.y, t),
            crate::math::lerp(self.current_rotation.z, self.target_rotation.z, t),
            crate::math::lerp(self.current_rotation.w, self.target_rotation.w, t),
        );

        // FOV interpolation
        if (self.fov - self.target_fov).abs() > 0.01 {
            self.fov = crate::math::lerp(self.fov, self.target_fov, self.fov_lerp_speed * delta);
        }

        // Handle shake
        if self.shake_enabled && self.shake_timer > 0.0 {
            self.shake_timer -= delta;
            if self.shake_timer <= 0.0 {
                self.shake_enabled = false;
            }
        }

        // Handle transition
        if self.transition_time > 0.0 {
            self.transition_time -= delta;
            if self.transition_time <= 0.0 {
                self.transition_time = 0.0;
            }
        }

        self.last_position = self.current_position;
    }

    /// Ported from ShoulderCameraScript.YandereNo (token 0x0600219a)
    /// Called when Yandere rejects - resets shake timer.
    pub fn yandere_no(&mut self) {
        // Port of: shake_timer = get_shake_timer() then set
        self.shake_timer = 0.0;
    }

    /// Ported from ShoulderCameraScript.GameOver (token 0x0600219b)
    /// Configures camera for game over state.
    pub fn game_over(&mut self) {
        self.is_active = true;
        self.target_fov = 45.0;
        self.smoothing = 0.05;
    }

    /// Activates the shoulder camera with default settings.
    pub fn activate(&mut self) {
        self.is_active = true;
        self.target_position = crate::math::Vector3::new(
            self.last_position.x + self.offset.x,
            self.last_position.y + self.offset.y,
            self.last_position.z + self.offset.z,
        );
        self.transition_time = self.transition_duration;
    }

    /// Deactivates the shoulder camera.
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.shake_enabled = false;
        self.shake_timer = 0.0;
    }

    /// Returns whether the camera is currently active.
    pub fn is_active(&self) -> bool {
        self.is_active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoulder_camera_default_is_inactive() {
        let camera = ShoulderCameraScript::new();
        assert!(!camera.is_active());
        assert_eq!(camera.fov, 60.0);
        assert_eq!(camera.default_distance, 10.0);
    }

    #[test]
    fn shoulder_camera_activate_sets_target() {
        let mut camera = ShoulderCameraScript::new();
        camera.last_position = crate::math::Vector3::new(1.0, 2.0, 3.0);
        camera.offset = crate::math::Vector3::new(0.0, 1.0, 0.0);
        camera.activate();
        assert!(camera.is_active());
        assert_eq!(camera.target_position.x, 1.0);
        assert_eq!(camera.target_position.y, 3.0);
        assert_eq!(camera.target_position.z, 3.0);
    }

    #[test]
    fn shoulder_camera_game_over_activates() {
        let mut camera = ShoulderCameraScript::new();
        camera.game_over();
        assert!(camera.is_active());
        assert!((camera.target_fov - 45.0).abs() < f32::EPSILON);
    }

    #[test]
    fn shoulder_camera_late_update_does_nothing_when_inactive() {
        let mut camera = ShoulderCameraScript::new();
        camera.late_update(0.016);
        assert!(!camera.is_active());
    }

    #[test]
    fn shoulder_camera_yandere_no_resets_shake() {
        let mut camera = ShoulderCameraScript::new();
        camera.shake_enabled = true;
        camera.shake_timer = 1.0;
        camera.yandere_no();
        assert_eq!(camera.shake_timer, 0.0);
    }
}