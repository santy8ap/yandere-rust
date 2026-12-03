//! Engine-independent port of `DisclaimerScript.cs`.
//!
//! Both warning scenes fade a black sprite to transparent and wait for input.
//! The first fades back to black and the second fades to white. Unity input
//! and `SceneManager` are replaced by explicit flags and a [`DisclaimerAction`].

use serde::{Deserialize, Serialize};

use crate::math::{Color, move_towards};
use crate::names::scene_names;
use crate::{enums::InputDeviceType, game_globals};

/// What the scene should do after an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisclaimerAction {
    None,
    Quit,
    LoadScene(&'static str),
}

/// Port of the fields and `Update` state machine of `DisclaimerScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DisclaimerState {
    /// `Darkness.color` (only the alpha is animated).
    pub darkness: Color,
    /// `AnyButton`.
    pub any_button: bool,
    /// `Fade`.
    pub fade: bool,
    /// `SceneID`.
    pub scene_id: i32,
}

impl DisclaimerState {
    /// Instantiate the enabled component with the values serialized in this build.
    pub fn from_scene(scene: &str) -> Option<Self> {
        match scene {
            scene_names::DISCLAIMER_SCENE => Some(Self::new(1, true)),
            scene_names::YOU_TUBE_WARNING_SCENE => Some(Self::new(2, false)),
            _ => None,
        }
    }

    /// `DisclaimerScript.Start`: `Darkness.alpha = 1f`.
    pub fn new(scene_id: i32, any_button: bool) -> Self {
        Self {
            darkness: Color::new(0.0, 0.0, 0.0, 1.0),
            any_button,
            fade: false,
            scene_id,
        }
    }

    /// Full scene update. Sample the input device on the current frame and store it
    /// when the exit fade crosses the load threshold.
    pub fn update_with_device(
        &mut self,
        delta_time: f32,
        escape: bool,
        any_key_down: bool,
        xbox_a: bool,
        device: InputDeviceType,
    ) -> DisclaimerAction {
        let action = self.update(delta_time, escape, any_key_down, xbox_a);
        if matches!(action, DisclaimerAction::LoadScene(_)) {
            game_globals::set_last_input_type(device as i32);
        }
        action
    }

    /// Advance the animation and return the navigation action without sampling a device.
    pub fn update(
        &mut self,
        delta_time: f32,
        escape: bool,
        any_key_down: bool,
        xbox_a: bool,
    ) -> DisclaimerAction {
        if !self.fade {
            self.darkness.a = move_towards(self.darkness.a, 0.0, delta_time * 2.0);
            if self.darkness.a < 0.0001 {
                if escape {
                    return DisclaimerAction::Quit;
                }
                if (self.any_button && any_key_down) || (!self.any_button && xbox_a) {
                    if self.scene_id == 2 {
                        self.darkness = Color::new(1.0, 1.0, 1.0, 0.0);
                    }
                    self.fade = true;
                }
            }
            return DisclaimerAction::None;
        }

        self.darkness.a = move_towards(self.darkness.a, 1.0, delta_time * 2.0);
        if self.darkness.a > 0.999 {
            if self.scene_id == 1 {
                return DisclaimerAction::LoadScene(scene_names::YOU_TUBE_WARNING_SCENE);
            }
            return DisclaimerAction::LoadScene(scene_names::WELCOME_SCENE);
        }
        DisclaimerAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_black_and_fades_to_transparent() {
        let mut state = DisclaimerState::new(1, false);
        assert_eq!(state.darkness.a, 1.0);

        assert_eq!(
            state.update(0.1, false, false, false),
            DisclaimerAction::None
        );
        assert!((state.darkness.a - 0.8).abs() < 1e-6);

        state.update(1.0, false, false, false);
        assert_eq!(state.darkness.a, 0.0);
    }

    #[test]
    fn escape_quits_only_after_the_fade_reaches_the_threshold() {
        let mut state = DisclaimerState::new(1, false);
        assert_eq!(
            state.update(0.1, true, false, false),
            DisclaimerAction::None
        );
        state.update(1.0, false, false, false);
        assert_eq!(
            state.update(0.0, true, false, false),
            DisclaimerAction::Quit
        );
    }

    #[test]
    fn any_button_mode_accepts_any_key() {
        let mut state = DisclaimerState::new(1, true);
        state.update(1.0, false, false, false);
        assert_eq!(
            state.update(0.0, false, false, false),
            DisclaimerAction::None
        );
        assert_eq!(
            state.update(0.0, false, true, false),
            DisclaimerAction::None
        );
        assert!(state.fade);

        let action = state.update(1.0, false, false, false);
        assert_eq!(
            action,
            DisclaimerAction::LoadScene(scene_names::YOU_TUBE_WARNING_SCENE)
        );
    }

    #[test]
    fn xbox_a_mode_ignores_other_keys() {
        let mut state = DisclaimerState::new(2, false);
        state.update(1.0, false, false, false);
        state.update(0.0, false, true, false);
        assert!(!state.fade);

        state.update(0.0, false, false, true);
        assert!(state.fade);
        assert_eq!(state.darkness, Color::new(1.0, 1.0, 1.0, 0.0));

        let action = state.update(1.0, false, false, false);
        assert_eq!(
            action,
            DisclaimerAction::LoadScene(scene_names::WELCOME_SCENE)
        );
    }
}
