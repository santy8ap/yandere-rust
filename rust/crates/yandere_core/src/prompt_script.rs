use serde::{Deserialize, Serialize};

// Ported from PromptScript (Assembly-CSharp.dll, token 0x0200046f)
// 56 fields, 10 methods. Evidence: ev_d3b0b1cf4483e10866bfc4b327176ac66174cea535318d29be00357bec6c22e4
// UI prompt system: pause screen, student/yandere references, button objects.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PromptScript {
    pub pause_screen: Option<()>,
    pub my_student: Option<()>,
    pub yandere: Option<()>,
    pub button_object: Option<()>,
    pub active: bool,
    pub visible: bool,
}

impl Default for PromptScript {
    fn default() -> Self {
        Self {
            pause_screen: None,
            my_student: None,
            yandere: None,
            button_object: None,
            active: false,
            visible: false,
        }
    }
}

impl PromptScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the prompt UI.
    pub fn show(&mut self) {
        self.visible = true;
        self.active = true;
    }

    /// Hides the prompt UI.
    pub fn hide(&mut self) {
        self.visible = false;
        self.active = false;
    }

    /// Returns whether the prompt is currently visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_default_hidden() {
        let prompt = PromptScript::new();
        assert!(!prompt.is_visible());
        assert!(!prompt.active);
    }

    #[test]
    fn prompt_show_hide() {
        let mut prompt = PromptScript::new();
        prompt.show();
        assert!(prompt.is_visible());
        assert!(prompt.active);
        prompt.hide();
        assert!(!prompt.is_visible());
        assert!(!prompt.active);
    }
}