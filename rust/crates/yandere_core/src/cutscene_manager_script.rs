use serde::{Deserialize, Serialize};

// Ported from CutsceneManagerScript (Assembly-CSharp.dll, token 0x020002ba)
// 16 fields, 2 methods. Evidence: ev_d3b0b1cf4483e10866bfc4b327176ac66174cea535318d29be00357bec6c22e4
// Manages cinematic cutscenes: student/counselor references, dialogue text, voice clips, RGB color.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CutsceneManagerScript {
    pub student_manager: Option<()>,
    pub counselor: Option<()>,
    pub prompt_bar: Option<()>,
    pub end_of_day: Option<()>,
    pub portal: Option<()>,
    pub darkness: Option<()>,
    pub subtitle: Option<()>,
    pub voice: Vec<()>,
    pub text: Vec<String>,
    pub scheme: i32,
    pub phase: i32,
    pub line: i32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for CutsceneManagerScript {
    fn default() -> Self {
        Self {
            student_manager: None,
            counselor: None,
            prompt_bar: None,
            end_of_day: None,
            portal: None,
            darkness: None,
            subtitle: None,
            voice: Vec::new(),
            text: Vec::new(),
            scheme: 0,
            phase: 0,
            line: 0,
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        }
    }
}

impl CutsceneManagerScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a cutscene with the given scheme and dialogue lines.
    pub fn start_cutscene(&mut self, scheme: i32, lines: Vec<String>) {
        self.scheme = scheme;
        self.text = lines;
        self.phase = 0;
        self.line = 0;
    }

    /// Advances to the next dialogue line.
    pub fn next_line(&mut self) {
        self.line += 1;
        if (self.line as usize) >= self.text.len() {
            self.line = self.text.len() as i32;
            self.phase += 1;
        }
    }

    /// Sets the dialogue text color (RGB + alpha).
    pub fn set_text_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.r = r;
        self.g = g;
        self.b = b;
        self.a = a;
    }

    /// Returns whether the cutscene has finished all lines.
    pub fn is_finished(&self) -> bool {
        (self.line as usize) >= self.text.len()
    }

    /// Returns the current dialogue line.
    pub fn current_line(&self) -> Option<&str> {
        self.text.get(self.line as usize).map(|s| s.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutscene_default_empty() {
        let scene = CutsceneManagerScript::new();
        assert_eq!(scene.scheme, 0);
        assert_eq!(scene.phase, 0);
        assert_eq!(scene.line, 0);
        assert!(scene.is_finished());
    }

    #[test]
    fn cutscene_start_sets_scheme_and_lines() {
        let mut scene = CutsceneManagerScript::new();
        scene.start_cutscene(1, vec!["Line 1".to_string(), "Line 2".to_string()]);
        assert_eq!(scene.scheme, 1);
        assert_eq!(scene.line, 0);
        assert_eq!(scene.current_line(), Some("Line 1"));
        assert!(!scene.is_finished());
    }

    #[test]
    fn cutscene_next_line_advances() {
        let mut scene = CutsceneManagerScript::new();
        scene.start_cutscene(1, vec!["A".to_string(), "B".to_string()]);
        scene.next_line();
        assert_eq!(scene.line, 1);
        assert_eq!(scene.current_line(), Some("B"));
        scene.next_line();
        assert!(scene.is_finished());
    }

    #[test]
    fn cutscene_set_text_color() {
        let mut scene = CutsceneManagerScript::new();
        scene.set_text_color(1.0, 0.5, 0.0, 1.0);
        assert!((scene.r - 1.0).abs() < f32::EPSILON);
        assert!((scene.g - 0.5).abs() < f32::EPSILON);
        assert!((scene.b - 0.0).abs() < f32::EPSILON);
        assert!((scene.a - 1.0).abs() < f32::EPSILON);
    }
}