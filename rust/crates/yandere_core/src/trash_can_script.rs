//! Ported from TrashCanScript (Assembly-CSharp.dll)
//! Trash can system for hiding bodies and evidence.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrashCanScript {
    pub occupied: bool,
    pub body_id: i32,
    pub timer: f32,
}

impl Default for TrashCanScript {
    fn default() -> Self {
        Self {
            occupied: false,
            body_id: 0,
            timer: 0.0,
        }
    }
}

impl TrashCanScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hide_body(&mut self, body_id: i32) {
        self.occupied = true;
        self.body_id = body_id;
        self.timer = 0.0;
    }

    pub fn remove_body(&mut self) {
        self.occupied = false;
        self.body_id = 0;
        self.timer = 0.0;
    }

    pub fn is_occupied(&self) -> bool {
        self.occupied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trash_can_default_empty() {
        let can = TrashCanScript::new();
        assert!(!can.is_occupied());
        assert_eq!(can.body_id, 0);
    }

    #[test]
    fn hide_and_remove_body() {
        let mut can = TrashCanScript::new();
        can.hide_body(3);
        assert!(can.is_occupied());
        assert_eq!(can.body_id, 3);

        can.remove_body();
        assert!(!can.is_occupied());
        assert_eq!(can.body_id, 0);
    }
}