use serde::{Deserialize, Serialize};

// Ported from SecurityCameraManagerScript (Assembly-CSharp.dll, token 0x020004da)
// 1 field, 3 methods. Evidence: ev_e661a0aec5baf3e38278720aaf5f2176661647440d280c10b2324676daf26821
// Security camera management: camera switching, monitoring, and surveillance.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SecurityCameraManagerScript {
    pub cameras: Vec<()>,
    pub active_camera: i32,
    pub monitoring: bool,
    pub recording: bool,
}

impl Default for SecurityCameraManagerScript {
    fn default() -> Self {
        Self {
            cameras: Vec::new(),
            active_camera: 0,
            monitoring: false,
            recording: false,
        }
    }
}

impl SecurityCameraManagerScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a camera to the security system.
    pub fn add_camera(&mut self, camera: ()) {
        self.cameras.push(camera);
    }

    /// Switches to a different camera by index.
    pub fn switch_camera(&mut self, camera_index: i32) {
        if camera_index >= 0 && camera_index < self.cameras.len() as i32 {
            self.active_camera = camera_index;
        }
    }

    /// Starts or stops monitoring.
    pub fn toggle_monitoring(&mut self) {
        self.monitoring = !self.monitoring;
    }

    /// Returns whether monitoring is active.
    pub fn is_monitoring(&self) -> bool {
        self.monitoring
    }

    /// Returns the currently active camera index.
    pub fn get_active_camera(&self) -> i32 {
        self.active_camera
    }

    /// Returns the number of cameras.
    pub fn camera_count(&self) -> usize {
        self.cameras.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_camera_default_inactive() {
        let camera = SecurityCameraManagerScript::new();
        assert!(!camera.monitoring);
        assert_eq!(camera.active_camera, 0);
        assert_eq!(camera.camera_count(), 0);
    }

    #[test]
    fn security_camera_add_camera() {
        let mut camera = SecurityCameraManagerScript::new();
        camera.add_camera(());
        camera.add_camera(());
        assert_eq!(camera.camera_count(), 2);
    }

    #[test]
    fn security_camera_switch_camera() {
        let mut camera = SecurityCameraManagerScript::new();
        camera.add_camera(());
        camera.add_camera(());
        camera.add_camera(());
        camera.switch_camera(2);
        assert_eq!(camera.get_active_camera(), 2);
    }

    #[test]
    fn security_camera_toggle_monitoring() {
        let mut camera = SecurityCameraManagerScript::new();
        assert!(!camera.is_monitoring());
        camera.toggle_monitoring();
        assert!(camera.is_monitoring());
        camera.toggle_monitoring();
        assert!(!camera.is_monitoring());
    }
}