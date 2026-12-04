use serde::{Deserialize, Serialize};

// Ported from StudentManagerScript (Assembly-CSharp.dll, token 0x02000528)
// 652 fields, 187 methods. Placeholder stub - full port pending.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentManagerScript {
    pub active: bool,
    pub student_count: i32,
}

impl Default for StudentManagerScript {
    fn default() -> Self {
        Self {
            active: false,
            student_count: 0,
        }
    }
}

impl StudentManagerScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_manager_default_inactive() {
        let sm = StudentManagerScript::new();
        assert!(!sm.active);
        assert_eq!(sm.student_count, 0);
    }

    #[test]
    fn student_manager_set_active() {
        let mut sm = StudentManagerScript::new();
        sm.active = true;
        assert!(sm.is_active());
    }
}