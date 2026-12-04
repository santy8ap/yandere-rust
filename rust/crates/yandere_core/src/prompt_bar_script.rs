//! Ported from PromptBarScript (Assembly-CSharp.dll)
//! UI prompt bar system.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PromptBarScript {
    pub visible: bool,
    pub prompt_text: String,
    pub timer: f32,
}

impl Default for PromptBarScript {
    fn default() -> Self {
        Self {
            visible: false,
            prompt_text: String::new(),
            timer: 0.0,
        }
    }
}

impl PromptBarScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, text: &str) {
        self.visible = true;
        self.prompt_text = text.to_string();
        self.timer = 0.0;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.prompt_text.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_bar_default_hidden() {
        let bar = PromptBarScript::new();
        assert!(!bar.visible);
        assert!(bar.prompt_text.is_empty());
    }

    #[test]
    fn show_and_hide() {
        let mut bar = PromptBarScript::new();
        bar.show("Press E to interact");
        assert!(bar.visible);
        assert_eq!(bar.prompt_text, "Press E to interact");

        bar.hide();
        assert!(!bar.visible);
        assert!(bar.prompt_text.is_empty());
    }
}