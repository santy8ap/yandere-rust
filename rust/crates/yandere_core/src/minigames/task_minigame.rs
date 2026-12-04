//! Engine-independent port of `TaskMinigameScript.cs`.
//!
//! This is the quick-time button minigame used by the gravure photo-shoot
//! task.  A random face button is shown, the player has one second to press
//! it, and five correct presses complete the shoot.  The original uses Unity
//! `Random.Range`; this port takes the random button as an argument so the
//! state machine stays deterministic and testable.

use serde::{Deserialize, Serialize};

use crate::math::lerp;

/// The four face buttons used by the minigame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameButton {
    A = 1,
    B = 2,
    X = 3,
    Y = 4,
}

impl GameButton {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            1 => Some(Self::A),
            2 => Some(Self::B),
            3 => Some(Self::X),
            4 => Some(Self::Y),
            _ => None,
        }
    }
}

/// Sound cue requested by the minigame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MinigameSound {
    Success,
    Fail,
}

/// Mutations produced by `TaskMinigameScript.Update` / `Start` / `End`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskMinigameTick {
    pub scale: f32,
    pub timer: f32,
    pub circle_fill: Option<f32>,
    pub circle_enabled: Option<bool>,
    pub bg_enabled: Option<bool>,
    pub prompt_shown: Option<usize>,
    pub prompt_hidden: Option<usize>,
    pub button_id: Option<usize>,
    pub current_button: Option<GameButton>,
    /// A new random button must be chosen (the timer expired with no active
    /// button).  The original does this internally with `Random.Range`.
    pub choose_button: bool,
    pub progress: Option<i32>,
    pub failure: bool,
    pub success: bool,
    pub notification: Option<&'static str>,
    pub sound: Option<MinigameSound>,
    pub ended: bool,
    pub gravure_complete: bool,
    pub gravure_prompt_disabled: bool,
    pub gravure_id: Option<usize>,
    /// `Yandere.SenpaiFilter.enabled = false`.
    pub senpai_filter_enabled: Option<bool>,
    /// `Yandere.Jukebox.gameObject.SetActive(true)`.
    pub jukebox_active: Option<bool>,
    /// `Yandere.RPGCamera.enabled = true`.
    pub rpg_camera_enabled: Option<bool>,
    /// `Yandere.CanMove = true`.
    pub can_move: Option<bool>,
    /// `CameraFlashes.SetActive(false)`.
    pub camera_flashes_active: Option<bool>,
    pub stop_music: bool,
}

/// Port of `TaskMinigameScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskMinigame {
    pub current_button: Option<GameButton>,
    pub failure: bool,
    pub success: bool,
    pub show: bool,
    pub button_id: usize,
    pub progress: i32,
    pub limit: i32,
    /// Index into `GravureAnims`.
    pub id: usize,
    pub gravure_anims_len: usize,
    pub gravure_id: usize,
    pub timer: f32,
    /// `transform.localScale.x` (the original animates all three axes).
    pub scale: f32,
    pub circle_fill: f32,
    pub circle_enabled: bool,
    pub bg_enabled: bool,
    /// `ButtonPrompts[1..4].enabled`.
    pub prompt_enabled: [bool; 5],
    /// `ButtonPrompts[1..4].alpha`.
    pub prompt_alpha: [f32; 5],
}

impl Default for TaskMinigame {
    fn default() -> Self {
        Self {
            current_button: None,
            failure: false,
            success: false,
            show: false,
            button_id: 0,
            progress: 0,
            limit: 5,
            id: 0,
            gravure_anims_len: 0,
            gravure_id: 0,
            timer: 0.0,
            scale: 0.0,
            circle_fill: 0.0,
            circle_enabled: false,
            bg_enabled: false,
            prompt_enabled: [false; 5],
            prompt_alpha: [0.0; 5],
        }
    }
}

impl TaskMinigame {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskMinigameScript.Start`.
    pub fn start(&mut self) {
        self.scale = 0.0;
        for i in 1..5 {
            self.prompt_enabled[i] = false;
            self.prompt_alpha[i] = 0.0;
        }
        self.circle_enabled = false;
        self.bg_enabled = false;
    }

    /// `TaskMinigameScript.ChooseButton`.
    ///
    /// `random_button` is the injected `Random.Range(1, 5)` value.  The
    /// original loops until the new button differs from the previous one.
    pub fn choose_button(&mut self, random_button: usize) -> TaskMinigameTick {
        for i in 1..5 {
            self.prompt_enabled[i] = false;
            self.prompt_alpha[i] = 0.0;
        }

        let mut choice = random_button.clamp(1, 4);
        if choice == self.button_id {
            choice = choice % 4 + 1;
        }
        self.button_id = choice;
        self.current_button = GameButton::from_index(choice);
        self.prompt_enabled[choice] = true;
        self.prompt_alpha[choice] = 1.0;
        self.circle_enabled = true;
        self.bg_enabled = true;

        TaskMinigameTick {
            prompt_shown: Some(choice),
            button_id: Some(choice),
            current_button: self.current_button,
            choose_button: true,
            circle_enabled: Some(true),
            bg_enabled: Some(true),
            ..Default::default()
        }
    }

    /// `TaskMinigameScript.Update`.
    pub fn update(
        &mut self,
        delta: f32,
        pressed: Option<GameButton>,
        random_button: usize,
    ) -> TaskMinigameTick {
        let mut tick = TaskMinigameTick::default();

        if !self.show {
            if self.scale > 0.1 {
                // The decompiled source lerps towards `Vector3.one` here,
                // which would never hide the window; the intended animation
                // shrinks it back to zero.
                self.scale = lerp(self.scale, 0.0, delta * 10.0);
                if self.scale < 0.1 {
                    self.scale = 0.0;
                }
                tick.scale = self.scale;
            }
            return tick;
        }

        self.scale = lerp(self.scale, 1.0, delta * 10.0);
        tick.scale = self.scale;
        self.timer += delta;
        tick.timer = self.timer;

        if self.timer > 1.0 {
            if self.button_id == 0 {
                let mut chosen = self.choose_button(random_button);
                chosen.scale = tick.scale;
                self.timer = 0.0;
                chosen.timer = 0.0;
                return chosen;
            }
            self.failure = true;
            tick.failure = true;
            tick.notification = Some("Failure!");
            tick.sound = Some(MinigameSound::Fail);
            self.end(&mut tick);
            return tick;
        }

        if self.button_id <= 0 {
            return tick;
        }

        self.circle_fill = 1.0 - self.timer;
        tick.circle_fill = Some(self.circle_fill);

        let Some(pressed) = pressed else {
            return tick;
        };

        if Some(pressed) != self.current_button {
            self.failure = true;
            tick.failure = true;
            tick.notification = Some("Failure!");
            tick.sound = Some(MinigameSound::Fail);
            self.end(&mut tick);
            return tick;
        }

        self.prompt_enabled[self.button_id] = false;
        self.prompt_alpha[self.button_id] = 0.0;
        tick.prompt_hidden = Some(self.button_id);
        self.circle_enabled = false;
        self.bg_enabled = false;
        tick.circle_enabled = Some(false);
        tick.bg_enabled = Some(false);

        self.button_id = 0;
        self.current_button = None;
        self.timer = 0.0;
        self.progress += 1;
        tick.button_id = Some(0);
        tick.progress = Some(self.progress);

        if self.progress == self.limit {
            self.success = true;
            tick.success = true;
            tick.notification = Some("Success!");
            tick.sound = Some(MinigameSound::Success);
            self.end(&mut tick);
            tick.gravure_complete = true;
            tick.gravure_prompt_disabled = true;
        } else if self.gravure_anims_len > 0 {
            self.gravure_id += 1;
            if self.gravure_id == self.gravure_anims_len {
                self.gravure_id = 1;
            }
            tick.gravure_id = Some(self.gravure_id);
        }

        tick
    }

    /// `TaskMinigameScript.End`.
    pub fn end(&mut self, tick: &mut TaskMinigameTick) {
        for i in 1..5 {
            self.prompt_enabled[i] = false;
            self.prompt_alpha[i] = 0.0;
        }
        self.circle_enabled = false;
        self.bg_enabled = false;
        self.progress = 0;
        self.button_id = 0;
        self.current_button = None;
        self.show = false;
        self.timer = 0.0;
        self.limit = 5;

        tick.ended = true;
        tick.circle_enabled = Some(false);
        tick.bg_enabled = Some(false);
        tick.senpai_filter_enabled = Some(false);
        tick.jukebox_active = Some(true);
        tick.rpg_camera_enabled = Some(true);
        tick.can_move = Some(true);
        tick.camera_flashes_active = Some(false);
        tick.stop_music = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_hides_every_widget() {
        let mut game = TaskMinigame::new();
        game.scale = 1.0;
        game.prompt_enabled[1] = true;
        game.circle_enabled = true;
        game.bg_enabled = true;

        game.start();

        assert_eq!(game.scale, 0.0);
        assert_eq!(game.prompt_enabled, [false; 5]);
        assert_eq!(game.prompt_alpha, [0.0; 5]);
        assert!(!game.circle_enabled);
        assert!(!game.bg_enabled);
    }

    #[test]
    fn timer_expiry_without_a_button_fails_and_ends() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.choose_button(1);

        let tick = game.update(1.1, None, 1);

        assert!(tick.failure);
        assert_eq!(tick.notification, Some("Failure!"));
        assert_eq!(tick.sound, Some(MinigameSound::Fail));
        assert!(tick.ended);
        assert!(!game.show);
        assert!(game.failure);
        assert_eq!(game.progress, 0);
    }

    #[test]
    fn timer_expiry_chooses_a_button_when_none_is_active() {
        let mut game = TaskMinigame::new();
        game.show = true;

        let tick = game.update(1.1, None, 2);

        assert!(tick.choose_button);
        assert_eq!(tick.button_id, Some(2));
        assert_eq!(tick.current_button, Some(GameButton::B));
        assert_eq!(tick.prompt_shown, Some(2));
        assert_eq!(tick.circle_enabled, Some(true));
        assert_eq!(game.timer, 0.0);
        assert!(game.prompt_enabled[2]);
    }

    #[test]
    fn choosing_the_same_button_wraps_to_the_next_one() {
        let mut game = TaskMinigame::new();
        game.button_id = 2;

        let tick = game.choose_button(2);

        assert_eq!(tick.button_id, Some(3));
        assert_eq!(tick.current_button, Some(GameButton::X));
    }

    #[test]
    fn wrong_button_fails() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.choose_button(1);

        let tick = game.update(0.2, Some(GameButton::B), 1);

        assert!(tick.failure);
        assert_eq!(tick.notification, Some("Failure!"));
        assert!(tick.ended);
        assert!(!game.show);
    }

    #[test]
    fn correct_button_advances_progress_and_hides_the_prompt() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.choose_button(1);

        let tick = game.update(0.2, Some(GameButton::A), 1);

        assert_eq!(tick.progress, Some(1));
        assert_eq!(tick.prompt_hidden, Some(1));
        assert_eq!(tick.circle_enabled, Some(false));
        assert_eq!(tick.bg_enabled, Some(false));
        assert_eq!(tick.button_id, Some(0));
        assert_eq!(game.progress, 1);
        assert_eq!(game.button_id, 0);
        assert_eq!(game.timer, 0.0);
        assert!(!game.prompt_enabled[1]);
    }

    #[test]
    fn final_correct_button_succeeds_and_completes_the_shoot() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.limit = 1;
        game.choose_button(4);

        let tick = game.update(0.2, Some(GameButton::Y), 4);

        assert!(tick.success);
        assert_eq!(tick.notification, Some("Success!"));
        assert_eq!(tick.sound, Some(MinigameSound::Success));
        assert!(tick.gravure_complete);
        assert!(tick.gravure_prompt_disabled);
        assert!(tick.ended);
        assert!(game.success);
        assert!(!game.show);
        assert_eq!(game.limit, 5);
    }

    #[test]
    fn correct_presses_advance_the_gravure_animation() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.limit = 3;
        game.gravure_anims_len = 3;
        game.choose_button(1);
        let tick = game.update(0.2, Some(GameButton::A), 1);
        assert_eq!(tick.gravure_id, Some(1));

        game.choose_button(2);
        let tick = game.update(0.2, Some(GameButton::B), 2);
        assert_eq!(tick.gravure_id, Some(2));

        game.choose_button(3);
        let tick = game.update(0.2, Some(GameButton::X), 3);
        assert!(tick.success);
        assert_eq!(tick.gravure_id, None);
    }

    #[test]
    fn circle_fill_counts_down_while_waiting() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.choose_button(1);

        let tick = game.update(0.25, None, 1);

        assert_eq!(tick.circle_fill, Some(0.75));
        assert_eq!(game.circle_fill, 0.75);
    }

    #[test]
    fn end_resets_state_and_restores_the_player_controls() {
        let mut game = TaskMinigame::new();
        game.show = true;
        game.progress = 3;
        game.button_id = 2;
        let mut tick = TaskMinigameTick::default();

        game.end(&mut tick);

        assert!(tick.ended);
        assert_eq!(tick.senpai_filter_enabled, Some(false));
        assert_eq!(tick.jukebox_active, Some(true));
        assert_eq!(tick.rpg_camera_enabled, Some(true));
        assert_eq!(tick.can_move, Some(true));
        assert_eq!(tick.camera_flashes_active, Some(false));
        assert!(tick.stop_music);
        assert!(!game.show);
        assert_eq!(game.progress, 0);
        assert_eq!(game.button_id, 0);
        assert_eq!(game.timer, 0.0);
        assert_eq!(game.limit, 5);
    }
}
