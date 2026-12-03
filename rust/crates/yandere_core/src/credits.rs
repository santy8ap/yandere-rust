//! Engine-independent port of `CreditsScript.cs`.
//!
//! The original spawns one `CreditJson` label every `TimerLimit` seconds,
//! fades to black when the song ends (or `Xbox_X` is pressed), and finally
//! loads the next scene.  Unity labels, audio sources and scene loading are
//! reduced to state plus a [`CreditsTick`] the Bevy layer can react to.

use serde::{Deserialize, Serialize};

use crate::credit_json::CreditJson;
use crate::math::move_towards;
use crate::names::scene_names;

/// What happened during one `CreditsScript.Update`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreditsTick {
    /// Index of the credit spawned this frame, if any.
    pub spawned: Option<usize>,
    /// `Darkness.color.a == 1f`: the caller may load the next scene.
    pub fade_complete: bool,
}

/// Port of the fields and `Update` state machine of `CreditsScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreditsState {
    /// `SpeedUpFactor`.
    pub speed_up_factor: f32,
    /// `MusicTimer`.
    pub music_timer: f32,
    /// `TimerLimit`, set when a credit is spawned.
    pub timer_limit: f32,
    /// `Speed`.
    pub speed: f32,
    /// `Timer`.
    pub timer: f32,
    /// `Eighties`.
    pub eighties: bool,
    /// `FadeOut`.
    pub fade_out: bool,
    /// `Begin`.
    pub begin: bool,
    /// `Dark`.
    pub dark: bool,
    /// `ID`: index of the next credit.
    pub id: usize,
    /// Number of entries in `JSON.Credits`.
    pub credits_len: usize,
    /// `Darkness.color.a`.
    pub darkness_alpha: f32,
    /// `Jukebox.clip.length`.
    pub music_length: f32,
    /// `Jukebox.volume`.
    pub volume: f32,
    /// `Time.timeScale`, changed by the `-` / `=` debug keys.
    pub time_scale: f32,
    /// `Jukebox.pitch`.
    pub pitch: f32,
}

impl CreditsState {
    /// `CreditsScript.Start` with the scene / audio choices supplied by the
    /// caller.  `dark` corresponds to `TransitionToPostCredits || DarkEnding`.
    pub fn new(credits_len: usize, eighties: bool, dark: bool, music_length: f32) -> Self {
        Self {
            speed_up_factor: 1.0,
            music_timer: 0.0,
            timer_limit: 0.0,
            speed: 1.0,
            timer: 0.0,
            eighties,
            fade_out: false,
            begin: false,
            dark,
            id: 0,
            credits_len,
            darkness_alpha: 0.0,
            music_length,
            volume: 1.0,
            time_scale: 1.0,
            pitch: 1.0,
        }
    }

    /// `CreditsScript.Start` reading the real globals.
    ///
    /// The original clears `GameGlobals.DarkEnding` when it enters the dark
    /// credits; this wrapper preserves that side effect.
    pub fn from_globals(credits_len: usize, music_length: f32) -> Self {
        use crate::globals::game_globals;

        let eighties = game_globals::eighties();
        let dark = game_globals::transition_to_post_credits() || game_globals::dark_ending();
        if dark {
            game_globals::set_dark_ending(false);
        }
        Self::new(credits_len, eighties, dark, music_length)
    }

    /// `ShouldStopCredits => ID == JSON.Credits.Length`.
    pub fn should_stop_credits(&self) -> bool {
        self.id == self.credits_len
    }

    /// `CreditsScript.Update`.
    pub fn update(
        &mut self,
        credits: &[CreditJson],
        delta_time: f32,
        x_pressed: bool,
        minus_pressed: bool,
        equals_pressed: bool,
    ) -> CreditsTick {
        let mut tick = CreditsTick::default();
        self.music_timer += delta_time;

        if !self.begin {
            self.timer += delta_time;
            if self.timer > 1.0 {
                self.begin = true;
                self.timer = 0.0;
                tick.spawned = self.spawn_credit(credits);
            }
        } else {
            if !self.should_stop_credits() {
                self.timer += delta_time * self.speed;
                if self.timer >= self.timer_limit {
                    tick.spawned = self.spawn_credit(credits);
                    self.timer -= self.timer_limit;
                }
            }
            if x_pressed || self.music_timer >= self.music_length {
                self.fade_out = true;
            }
        }

        if self.fade_out {
            self.darkness_alpha = move_towards(self.darkness_alpha, 1.0, delta_time);
            self.volume -= delta_time;
            if self.darkness_alpha == 1.0 {
                tick.fade_complete = true;
            }
        }

        // Debug time-scale keys from the original.
        if minus_pressed {
            self.time_scale -= 1.0;
        } else if equals_pressed {
            self.time_scale += 1.0;
        }
        if minus_pressed || equals_pressed {
            self.pitch = self.time_scale;
        }

        tick
    }

    /// `SpawnCredit`: consume the next entry and update `TimerLimit`.
    fn spawn_credit(&mut self, credits: &[CreditJson]) -> Option<usize> {
        let index = self.id;
        let credit = credits.get(index)?;
        self.timer_limit = credit.size() as f32 * self.speed_up_factor;
        self.id += 1;
        Some(index)
    }

    /// The scene chain at the end of `CreditsScript.Update`.
    pub fn scene_after_credits(
        &self,
        week: i32,
        came_from_title_screen: bool,
        alternate_timeline: bool,
        true_ending: bool,
    ) -> &'static str {
        if !self.eighties && week == 3 {
            scene_names::NEW_TITLE_SCENE
        } else if came_from_title_screen {
            scene_names::NEW_TITLE_SCENE
        } else if alternate_timeline {
            scene_names::FUN_GAME_OVER_SCENE
        } else if true_ending {
            scene_names::TRUE_ENDING_SCENE
        } else {
            scene_names::NEW_TITLE_SCENE
        }
    }

    /// `scene_after_credits` using the current save globals.
    pub fn scene_after_credits_from_globals(&self) -> &'static str {
        use crate::globals::{date_globals, game_globals};

        self.scene_after_credits(
            date_globals::week(),
            game_globals::came_from_title_screen(),
            game_globals::alternate_timeline(),
            game_globals::true_ending(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn credits() -> Vec<CreditJson> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Credits.json");
        CreditJson::load_from_json(path).expect("Credits.json")
    }

    #[test]
    fn start_waits_one_second_before_spawning_the_first_credit() {
        let credits = credits();
        let mut state = CreditsState::new(credits.len(), false, false, 100.0);

        let tick = state.update(&credits, 0.5, false, false, false);
        assert!(!state.begin);
        assert_eq!(tick.spawned, None);

        let tick = state.update(&credits, 0.6, false, false, false);
        assert!(state.begin);
        assert_eq!(tick.spawned, Some(0));
        assert_eq!(state.id, 1);
        assert_eq!(state.timer, 0.0);
        assert_eq!(state.timer_limit, 1.0);
    }

    #[test]
    fn credits_spawn_every_timer_limit_and_stop_at_the_end() {
        let credits = credits();
        let mut state = CreditsState::new(3, false, false, 100.0);
        state.update(&credits, 1.1, false, false, false); // spawn 0, limit 1

        let tick = state.update(&credits, 1.0, false, false, false);
        assert_eq!(tick.spawned, Some(1));
        assert_eq!(state.id, 2);
        assert_eq!(state.timer, 0.0);

        let tick = state.update(&credits, 1.0, false, false, false);
        assert_eq!(tick.spawned, Some(2));
        assert_eq!(state.id, 3);
        assert!(state.should_stop_credits());

        let tick = state.update(&credits, 5.0, false, false, false);
        assert_eq!(tick.spawned, None);
        assert_eq!(state.id, 3);
    }

    #[test]
    fn pressing_x_or_finishing_the_song_fades_out() {
        let credits = credits();
        let mut state = CreditsState::new(1, false, false, 100.0);
        state.update(&credits, 1.1, false, false, false);

        state.update(&credits, 0.1, true, false, false);
        assert!(state.fade_out);
        let tick = state.update(&credits, 1.0, false, false, false);
        assert!(tick.fade_complete);
        assert_eq!(state.darkness_alpha, 1.0);
        assert_eq!(state.volume, 0.9 - 1.0);

        let mut state = CreditsState::new(1, false, false, 2.0);
        state.update(&credits, 1.1, false, false, false);
        state.update(&credits, 1.0, false, false, false);
        assert!(state.fade_out);
    }

    #[test]
    fn debug_keys_change_time_scale_and_pitch() {
        let credits = credits();
        let mut state = CreditsState::new(1, false, false, 100.0);
        state.update(&credits, 1.1, false, true, false);
        assert_eq!(state.time_scale, 0.0);
        assert_eq!(state.pitch, 0.0);

        state.update(&credits, 0.1, false, false, true);
        assert_eq!(state.time_scale, 1.0);
        assert_eq!(state.pitch, 1.0);
    }

    #[test]
    fn scene_chain_matches_the_original() {
        let credits = credits();
        let normal = CreditsState::new(credits.len(), false, false, 100.0);
        assert_eq!(
            normal.scene_after_credits(1, false, false, false),
            scene_names::NEW_TITLE_SCENE
        );
        assert_eq!(
            normal.scene_after_credits(3, false, false, false),
            scene_names::NEW_TITLE_SCENE
        );
        assert_eq!(
            normal.scene_after_credits(1, true, false, false),
            scene_names::NEW_TITLE_SCENE
        );
        assert_eq!(
            normal.scene_after_credits(1, false, true, false),
            scene_names::FUN_GAME_OVER_SCENE
        );
        assert_eq!(
            normal.scene_after_credits(1, false, false, true),
            scene_names::TRUE_ENDING_SCENE
        );

        let eighties = CreditsState::new(credits.len(), true, false, 100.0);
        assert_eq!(
            eighties.scene_after_credits(3, false, false, false),
            scene_names::NEW_TITLE_SCENE
        );
    }
}
