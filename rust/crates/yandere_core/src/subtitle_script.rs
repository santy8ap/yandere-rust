use serde::{Deserialize, Serialize};

// Ported from SubtitleScript (Assembly-CSharp.dll, token 0x02000530)
// 589 fields, 11 methods. Evidence: ev_d3b0b1cf4483e10866bfc4b327176ac66174cea535318d29be00357bec6c22e4
// Subtitle/UI text display system for cutscenes and dialogue.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubtitleScript {
    pub visible: bool,
    pub current_text: String,
    pub fade_in: bool,
    pub fade_out: bool,
    pub timer: f32,
    pub display_time: f32,
}

impl Default for SubtitleScript {
    fn default() -> Self {
        Self {
            visible: false,
            current_text: String::new(),
            fade_in: false,
            fade_out: false,
            timer: 0.0,
            display_time: 3.0,
        }
    }
}

impl SubtitleScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows a subtitle with the given text.
    pub fn show(&mut self, text: &str) {
        self.current_text = text.to_string();
        self.visible = true;
        self.fade_in = true;
        self.fade_out = false;
        self.timer = 0.0;
    }

    /// Hides the subtitle.
    pub fn hide(&mut self) {
        self.visible = false;
        self.fade_out = true;
    }

    /// Updates the subtitle each frame.
    pub fn update(&mut self, delta: f32) {
        if !self.visible {
            return;
        }
        self.timer += delta;
        if self.timer >= self.display_time {
            self.hide();
        }
    }

    /// Returns whether the subtitle is visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Returns the current subtitle text.
    pub fn get_text(&self) -> &str {
        &self.current_text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitle_default_hidden() {
        let sub = SubtitleScript::new();
        assert!(!sub.is_visible());
        assert_eq!(sub.get_text(), "");
    }

    #[test]
    fn subtitle_show_sets_text() {
        let mut sub = SubtitleScript::new();
        sub.show("Hello");
        assert!(sub.is_visible());
        assert_eq!(sub.get_text(), "Hello");
    }

    #[test]
    fn subtitle_hide() {
        let mut sub = SubtitleScript::new();
        sub.show("Test");
        sub.hide();
        assert!(!sub.is_visible());
    }
}