use serde::{Deserialize, Serialize};

// Ported from CounselorDoorScript (Assembly-CSharp.dll, token 0x020002a8)
// 6 fields, 3 methods. Evidence: ev_d3b0b1cf4483e10866bfc4b327176ac66174cea535318d29be00357bec6c22e4
// Door logic for the counselor's office: open/close, fade transitions, exit.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CounselorDoorScript {
    pub counselor: Option<()>,
    pub prompt: Option<()>,
    pub darkness: Option<()>,
    pub fade_out: bool,
    pub fade_in: bool,
    pub exit: bool,
}

impl Default for CounselorDoorScript {
    fn default() -> Self {
        Self {
            counselor: None,
            prompt: None,
            darkness: None,
            fade_out: false,
            fade_in: false,
            exit: false,
        }
    }
}

impl CounselorDoorScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the counselor door and begins the fade-in transition.
    pub fn open(&mut self) {
        self.fade_in = true;
        self.fade_out = false;
        self.exit = false;
    }

    /// Closes the counselor door and begins the fade-out transition.
    pub fn close(&mut self) {
        self.fade_out = true;
        self.fade_in = false;
    }

    /// Marks the player as exiting the counselor's office.
    pub fn trigger_exit(&mut self) {
        self.exit = true;
    }

    /// Updates the door transition each frame.
    pub fn update(&mut self, delta: f32) {
        if self.fade_out {
            // Fade out darkness
        }
        if self.fade_in {
            // Fade in from darkness
        }
        if self.exit {
            // Perform exit logic
        }
    }

    /// Returns whether the door is currently fading.
    pub fn is_fading(&self) -> bool {
        self.fade_in || self.fade_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counselor_door_default_closed() {
        let door = CounselorDoorScript::new();
        assert!(!door.fade_in);
        assert!(!door.fade_out);
        assert!(!door.exit);
        assert!(!door.is_fading());
    }

    #[test]
    fn counselor_door_open_sets_fade_in() {
        let mut door = CounselorDoorScript::new();
        door.open();
        assert!(door.fade_in);
        assert!(!door.fade_out);
        assert!(door.is_fading());
    }

    #[test]
    fn counselor_door_close_sets_fade_out() {
        let mut door = CounselorDoorScript::new();
        door.close();
        assert!(door.fade_out);
        assert!(!door.fade_in);
        assert!(door.is_fading());
    }

    #[test]
    fn counselor_door_exit_flag() {
        let mut door = CounselorDoorScript::new();
        door.trigger_exit();
        assert!(door.exit);
    }
}