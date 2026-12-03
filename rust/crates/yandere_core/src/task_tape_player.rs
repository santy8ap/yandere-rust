//! Engine-independent port of `TaskTapePlayerScript.cs`.
//!
//! The tape player is the prop used to record a melody for the music task.
//! The first prompt shows the recorder, the second starts recording, and once
//! enough notes have been recorded `MelodyCheck` reveals the stop button.

use serde::{Deserialize, Serialize};

/// Mutations produced by `TaskTapePlayerScript.Update` / `MelodyCheck`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaskTapePlayerTick {
    /// `TapePlayerObject.SetActive(value)`.
    pub tape_player_object_active: Option<bool>,
    /// `Prompt.HideButton[0] = value`.
    pub hide_button0: Option<bool>,
    /// `TapePlayer.MelodyRecording = value`.
    pub melody_recording: Option<bool>,
    /// `Prompt.Hide()`.
    pub hide_prompt: bool,
    /// `Prompt.enabled`.
    pub prompt_enabled: Option<bool>,
    /// `Prompt.HideButton[1] = value` from `MelodyCheck`.
    pub hide_button1: Option<bool>,
}

/// Port of `TaskTapePlayerScript`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskTapePlayer {
    pub notes_recorded: i32,
    /// `Prompt.HideButton[0..1]`.
    pub hide_button: [bool; 2],
    pub prompt_enabled: bool,
}

impl Default for TaskTapePlayer {
    fn default() -> Self {
        Self {
            notes_recorded: 0,
            // `HideButton[1]` starts hidden in the scene; `MelodyCheck`
            // reveals it once enough notes have been recorded.
            hide_button: [false, true],
            prompt_enabled: true,
        }
    }
}

impl TaskTapePlayer {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskTapePlayerScript.Update`.
    pub fn update(&mut self, circle0_fill: f32, circle1_fill: f32) -> TaskTapePlayerTick {
        let mut tick = TaskTapePlayerTick::default();

        if circle0_fill == 0.0 {
            self.hide_button[0] = true;
            tick.tape_player_object_active = Some(true);
            tick.hide_button0 = Some(true);
        }

        if circle1_fill == 0.0 {
            self.prompt_enabled = false;
            tick.melody_recording = Some(true);
            tick.tape_player_object_active = Some(false);
            tick.hide_prompt = true;
            tick.prompt_enabled = Some(false);
        }

        tick
    }

    /// `TaskTapePlayerScript.MelodyCheck`.
    pub fn melody_check(&mut self) -> TaskTapePlayerTick {
        if self.notes_recorded > 28 {
            self.hide_button[1] = false;
            return TaskTapePlayerTick {
                hide_button1: Some(false),
                ..Default::default()
            };
        }

        TaskTapePlayerTick::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_prompt_shows_the_tape_player_and_hides_its_button() {
        let mut tape_player = TaskTapePlayer::new();

        let tick = tape_player.update(0.0, 1.0);

        assert_eq!(tick.tape_player_object_active, Some(true));
        assert_eq!(tick.hide_button0, Some(true));
        assert!(!tick.hide_prompt);
        assert!(tape_player.hide_button[0]);
        assert!(tape_player.prompt_enabled);
    }

    #[test]
    fn second_prompt_starts_recording_and_closes_the_prompt() {
        let mut tape_player = TaskTapePlayer::new();

        let tick = tape_player.update(1.0, 0.0);

        assert_eq!(tick.melody_recording, Some(true));
        assert_eq!(tick.tape_player_object_active, Some(false));
        assert!(tick.hide_prompt);
        assert_eq!(tick.prompt_enabled, Some(false));
        assert!(!tape_player.prompt_enabled);
    }

    #[test]
    fn melody_check_reveals_the_stop_button_after_twenty_eight_notes() {
        let mut tape_player = TaskTapePlayer::new();
        tape_player.notes_recorded = 29;

        let tick = tape_player.melody_check();

        assert_eq!(tick.hide_button1, Some(false));
        assert!(!tape_player.hide_button[1]);
    }

    #[test]
    fn melody_check_keeps_the_stop_button_hidden_at_twenty_eight_notes() {
        let mut tape_player = TaskTapePlayer::new();
        tape_player.notes_recorded = 28;

        let tick = tape_player.melody_check();

        assert_eq!(tick, TaskTapePlayerTick::default());
        assert!(tape_player.hide_button[1]);
    }
}
