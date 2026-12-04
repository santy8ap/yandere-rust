use serde::{Deserialize, Serialize};

// Ported from HeartbrokenScript (Assembly-CSharp.dll, token 0x02000389)
// Confession/rejection cinematic system with subtitle, camera fading, and UI options.
// Evidence: ev_6c719c5a366e8a4a8e3766b5eaac59a31eb767f2e1acec2b3913864c76dd322e

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeartbrokenScript {
    pub phase: i32,
    pub timer: f32,
    pub heartbroken: bool,
    pub line_index: usize,
    pub confession_started: bool,
    pub confession_complete: bool,
    pub wait_for_input: bool,
    pub auto_advance: bool,
    pub skippable: bool,
    pub has_counselor: bool,
    pub has_radio: bool,
    pub has_listener: bool,
    pub clip_index: i32,
    pub line_duration: f32,
    pub darken_speed: f32,
    pub target_darkness: f32,
    pub current_darkness: f32,
    pub letter_index: i32,
    pub option_index: i32,
    pub show_options: bool,
    pub option_selected: bool,
    pub noticed_lines: Vec<String>,
    pub subtitle_text: Option<String>,
}

impl Default for HeartbrokenScript {
    fn default() -> Self {
        Self {
            phase: 0,
            timer: 0.0,
            heartbroken: false,
            line_index: 0,
            confession_started: false,
            confession_complete: false,
            wait_for_input: true,
            auto_advance: false,
            skippable: true,
            has_counselor: false,
            has_radio: false,
            has_listener: false,
            clip_index: 0,
            line_duration: 0.0,
            darken_speed: 1.0,
            target_darkness: 0.0,
            current_darkness: 0.0,
            letter_index: 0,
            option_index: 0,
            show_options: false,
            option_selected: false,
            noticed_lines: Vec::new(),
            subtitle_text: None,
        }
    }
}

impl HeartbrokenScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ported from HeartbrokenScript.Start (token 0x06001bee)
    pub fn start(&mut self) {
        self.wait_for_input = true;
        self.skippable = true;
        self.phase = 0;
        self.timer = 0.0;
        self.line_index = 0;
        self.confession_started = false;
        self.confession_complete = false;
        self.show_options = false;
        self.option_selected = false;
        self.current_darkness = 0.0;
    }

    /// Ported from HeartbrokenScript.Update (token 0x06001bef)
    pub fn update(&mut self, delta: f32) {
        if !self.confession_started {
            return;
        }
        self.timer += delta;
        if self.auto_advance && self.timer >= self.line_duration {
            self.advance_line();
            self.timer = 0.0;
        }
        self.darken();
    }

    /// Ported from HeartbrokenScript.UpdateSubtitle (token 0x06001bf0)
    pub fn update_subtitle(&mut self) {
        if self.line_index < self.noticed_lines.len() {
            let line = &self.noticed_lines[self.line_index];
            self.subtitle_text = Some(line.clone());
            self.letter_index = 0;
            self.option_index = 0;
        }
    }

    /// Ported from HeartbrokenScript.Darken (token 0x06001bf1)
    pub fn darken(&mut self) {
        if self.current_darkness < self.target_darkness {
            self.current_darkness =
                (self.current_darkness + self.darken_speed * 0.016).min(self.target_darkness);
        }
    }

    fn advance_line(&mut self) {
        self.line_index += 1;
        if self.line_index >= self.noticed_lines.len() {
            self.confession_complete = true;
            self.show_options = true;
        } else {
            self.update_subtitle();
        }
    }

    /// Starts the confession sequence.
    pub fn begin_confession(&mut self, lines: Vec<String>) {
        self.noticed_lines = lines;
        self.line_index = 0;
        self.confession_started = true;
        self.confession_complete = false;
        self.phase = 0;
        self.timer = 0.0;
        self.current_darkness = 0.0;
        self.update_subtitle();
    }

    /// Returns whether the confession sequence is complete.
    pub fn is_complete(&self) -> bool {
        self.confession_complete
    }

    /// Returns whether options are being shown.
    pub fn is_showing_options(&self) -> bool {
        self.show_options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbroken_start_initializes_state() {
        let mut script = HeartbrokenScript::new();
        script.begin_confession(vec!["Line 1".to_string(), "Line 2".to_string()]);
        script.start();
        assert!(script.wait_for_input);
        assert!(script.skippable);
        assert_eq!(script.phase, 0);
        assert_eq!(script.line_index, 0);
    }

    #[test]
    fn heartbroken_begin_confession_sets_lines() {
        let mut script = HeartbrokenScript::new();
        script.begin_confession(vec!["Hello".to_string()]);
        assert!(script.confession_started);
        assert!(!script.confession_complete);
        assert_eq!(script.subtitle_text, Some("Hello".to_string()));
    }

    #[test]
    fn heartbroken_advance_marks_complete() {
        let mut script = HeartbrokenScript::new();
        script.begin_confession(vec!["Only line".to_string()]);
        script.advance_line();
        assert!(script.confession_complete);
        assert!(script.show_options);
    }

    #[test]
    fn heartbroken_darken_clamps_to_target() {
        let mut script = HeartbrokenScript::new();
        script.target_darkness = 1.0;
        script.darken_speed = 1.0;
        script.current_darkness = 0.0;
        script.darken();
        assert!((script.current_darkness - 0.016).abs() < f32::EPSILON);
    }
}