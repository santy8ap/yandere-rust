//! Engine-independent port of `ClubWindowScript.cs`.
//!
//! The original is the prompt window that appears when the player talks to a
//! club leader: it offers to join, quit or start the club activity, pauses the
//! game with `Time.timeScale = 0.0001`, and animates the activity window.  The
//! port keeps the prompt state machine and returns [`ClubWindowUpdate`] flags
//! for the Bevy layer.

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::enums::{ClubType, StudentInteractionType};
use crate::math::{lerp, Vector3};

pub const EIGHTIES_PHOTO_ACTIVITY_DESC: &str = "Every member of the Photography Club reviews each others' photographs and shares advice on how to improve.";
pub const EIGHTIES_PHOTO_CLUB_DESC: &str = "If you join the Photography Club, you will gain access to a camera, and the Photography Club will not consider you to be a potential suspect if they are searching for a killer at school.";
pub const EIGHTIES_SCIENCE_ACTIVITY_DESC: &str =
    "The Science Club performs a wide variety of scientific experiments.";
pub const EIGHTIES_SCIENCE_CLUB_DESC: &str = "If you join the Science Club, you will have easy access to an emergency shower that can be used for changing out of a bloody outfit, and a vat of acid that can be used for disposing of corpses.";
pub const ACTIVITY_DESC: &str = "Club activities last until 6:00 PM. If you choose to participate in club activities now, the day will end.\n\nIf you don't join by 5:30 PM, you won't be able to participate in club activities today.\n\nIf you don't participate in club activities at least once a week, you will be removed from the club.";
pub const QUIT_DESC: &str =
    "Are you sure you want to quit this club? If you quit, you will never be allowed to return.";

/// What the player selected in the club window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClubWindowAction {
    #[default]
    None,
    Join,
    Quit,
    Activity,
    RefuseJoin,
    RefuseQuit,
    RefuseActivity,
}

/// Input for one `ClubWindowScript.Update`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClubWindowInput {
    pub delta_time: f32,
    pub xbox_a: bool,
    pub xbox_b: bool,
    pub xbox_x: bool,
    pub debug: bool,
    pub weekday: DayOfWeek,
}

/// The prompt labels produced by `ClubWindowScript.UpdateWindow`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubWindowPrompt {
    pub club_name: String,
    pub club_desc: String,
    pub bottom_label: String,
    pub buttons: Vec<&'static str>,
    pub prompt_show: bool,
}

/// Result of one `ClubWindowScript.Update`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClubWindowUpdate {
    pub action: ClubWindowAction,
    pub close_window: bool,
    pub time_scale: f32,
    pub activate_benefit: bool,
    pub deactivate_benefit: bool,
    pub quit_club: bool,
    pub club_activity_reminder: bool,
    pub update_booths: bool,
    /// `PlayerPrefs.SetInt("Delinquent", 1)` and `SetInt("a", 1)`.
    pub set_delinquent_pref: bool,
    pub target_interaction: Option<StudentInteractionType>,
    pub target_talk_timer: f32,
    pub target_club_phase: i32,
    pub prompt_show: bool,
    pub activity_window_scale: Vector3,
    pub info_visible: bool,
    pub warning_visible: bool,
}

impl Default for ClubWindowUpdate {
    fn default() -> Self {
        Self {
            action: ClubWindowAction::None,
            close_window: false,
            time_scale: 1.0,
            activate_benefit: false,
            deactivate_benefit: false,
            quit_club: false,
            club_activity_reminder: false,
            update_booths: false,
            set_delinquent_pref: false,
            target_interaction: None,
            target_talk_timer: 0.0,
            target_club_phase: 0,
            prompt_show: false,
            activity_window_scale: Vector3::ZERO,
            info_visible: false,
            warning_visible: false,
        }
    }
}

/// Port of the fields and methods of `ClubWindowScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClubWindow {
    pub window_open: bool,
    pub timer: f32,
    pub performing_activity: bool,
    pub activity_window_scale: Vector3,
    pub club: ClubType,
    pub quitting: bool,
    pub activity: bool,
    pub time_scale: f32,
    /// `ActivityDescs`, indexed by `ClubType`.
    pub activity_descs: Vec<String>,
    /// `ClubNames`, indexed by `ClubType`.
    pub club_names: Vec<String>,
    /// `ClubDescs`, indexed by `ClubType`.
    pub club_descs: Vec<String>,
    pub info_visible: bool,
    pub warning_visible: bool,
}

impl Default for ClubWindow {
    fn default() -> Self {
        Self {
            window_open: false,
            timer: 0.0,
            performing_activity: false,
            activity_window_scale: Vector3::ZERO,
            club: ClubType::None,
            quitting: false,
            activity: false,
            time_scale: 1.0,
            activity_descs: Vec::new(),
            club_names: Vec::new(),
            club_descs: Vec::new(),
            info_visible: false,
            warning_visible: false,
        }
    }
}

impl ClubWindow {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ClubWindowScript.Start`.
    ///
    /// The atmosphere branch is copied verbatim, including the fact that the
    /// `<= 0.8` branch can never be reached because `<= 0.9` catches it first.
    pub fn start(
        &mut self,
        eighties: bool,
        atmosphere: f32,
        low_atmosphere_desc: &str,
        med_atmosphere_desc: &str,
    ) {
        self.window_open = false;

        if eighties {
            self.set_activity_desc(7, EIGHTIES_PHOTO_ACTIVITY_DESC);
            self.set_club_desc(7, EIGHTIES_PHOTO_CLUB_DESC);
            self.set_activity_desc(8, EIGHTIES_SCIENCE_ACTIVITY_DESC);
            self.set_club_desc(8, EIGHTIES_SCIENCE_CLUB_DESC);
        }

        if atmosphere <= 0.9 {
            self.set_activity_desc(7, low_atmosphere_desc);
        } else if atmosphere <= 0.8 {
            self.set_activity_desc(7, med_atmosphere_desc);
        }
    }

    /// `ClubWindowScript.Update`.
    pub fn update(&mut self, input: &ClubWindowInput) -> ClubWindowUpdate {
        let mut out = ClubWindowUpdate {
            time_scale: self.time_scale,
            activity_window_scale: self.activity_window_scale,
            info_visible: self.info_visible,
            warning_visible: self.warning_visible,
            ..Default::default()
        };

        if self.window_open {
            if self.timer > 0.5 {
                self.time_scale = 0.0001;

                if input.xbox_a {
                    if !self.quitting && !self.activity {
                        out.action = ClubWindowAction::Join;
                        if self.club == ClubType::Delinquent && !input.debug {
                            out.set_delinquent_pref = true;
                        }
                        out.activate_benefit = true;
                        if input.weekday == DayOfWeek::Friday {
                            out.club_activity_reminder = true;
                        }
                    } else if self.quitting {
                        out.action = ClubWindowAction::Quit;
                        out.deactivate_benefit = true;
                        out.quit_club = true;
                        self.quitting = false;
                        out.update_booths = true;
                    } else if self.activity {
                        out.action = ClubWindowAction::Activity;
                    }

                    out.target_interaction = Some(match out.action {
                        ClubWindowAction::Join => StudentInteractionType::ClubJoin,
                        ClubWindowAction::Quit => StudentInteractionType::ClubQuit,
                        ClubWindowAction::Activity => StudentInteractionType::ClubActivity,
                        _ => StudentInteractionType::Idle,
                    });
                    out.target_talk_timer = 100.0;
                    out.target_club_phase = 2;
                    self.window_open = false;
                    self.time_scale = 1.0;
                    out.close_window = true;
                    out.time_scale = 1.0;
                }

                if input.xbox_b {
                    if !self.quitting && !self.activity {
                        out.action = ClubWindowAction::RefuseJoin;
                    } else if self.quitting {
                        out.action = ClubWindowAction::RefuseQuit;
                        self.quitting = false;
                    } else if self.activity {
                        out.action = ClubWindowAction::RefuseActivity;
                        self.activity = false;
                    }

                    out.target_interaction = Some(match out.action {
                        ClubWindowAction::RefuseJoin => StudentInteractionType::ClubJoin,
                        ClubWindowAction::RefuseQuit => StudentInteractionType::ClubQuit,
                        ClubWindowAction::RefuseActivity => StudentInteractionType::ClubActivity,
                        _ => StudentInteractionType::Idle,
                    });
                    out.target_talk_timer = 100.0;
                    out.target_club_phase = 3;
                    self.window_open = false;
                    self.time_scale = 1.0;
                    out.close_window = true;
                    out.time_scale = 1.0;
                }

                if input.xbox_x && !self.quitting && !self.activity {
                    if !self.warning_visible {
                        self.info_visible = false;
                        self.warning_visible = true;
                    } else {
                        self.info_visible = true;
                        self.warning_visible = false;
                    }
                    out.info_visible = self.info_visible;
                    out.warning_visible = self.warning_visible;
                }
            }

            self.timer += input.delta_time;
        }

        if self.performing_activity {
            self.activity_window_scale = lerp_vector3(
                self.activity_window_scale,
                Vector3::new(1.0, 1.0, 1.0),
                input.delta_time * 10.0,
            );
        } else if self.activity_window_scale.x > 0.1 {
            self.activity_window_scale = lerp_vector3(
                self.activity_window_scale,
                Vector3::ZERO,
                input.delta_time * 10.0,
            );
        } else if self.activity_window_scale.x != 0.0 {
            self.activity_window_scale = Vector3::ZERO;
        }

        out.time_scale = self.time_scale;
        out.activity_window_scale = self.activity_window_scale;
        out.info_visible = self.info_visible;
        out.warning_visible = self.warning_visible;
        out
    }

    /// `ClubWindowScript.UpdateWindow`.
    pub fn update_window(&mut self) -> ClubWindowPrompt {
        let club_name = self
            .club_names
            .get(self.club as usize)
            .cloned()
            .unwrap_or_default();

        let mut prompt = ClubWindowPrompt {
            club_name,
            prompt_show: true,
            ..Default::default()
        };

        if !self.quitting && !self.activity {
            prompt.club_desc = self
                .club_descs
                .get(self.club as usize)
                .cloned()
                .unwrap_or_default()
                .replace('@', "\n");
            prompt.buttons = vec!["Accept", "Refuse", "More Info"];
            prompt.bottom_label = format!("Will you join the {}?", prompt.club_name);
        } else if self.activity {
            prompt.club_desc = ACTIVITY_DESC.to_owned();
            prompt.buttons = vec!["Yes", "No"];
            prompt.bottom_label = "Will you participate in club activities?".to_owned();
        } else if self.quitting {
            prompt.club_desc = QUIT_DESC.to_owned();
            prompt.buttons = vec!["Confirm", "Deny"];
            prompt.bottom_label = format!("Will you quit the {}?", prompt.club_name);
        }

        self.info_visible = true;
        self.warning_visible = false;
        self.window_open = true;
        self.timer = 0.0;
        prompt
    }

    fn set_activity_desc(&mut self, index: usize, text: &str) {
        if self.activity_descs.len() <= index {
            self.activity_descs.resize(index + 1, String::new());
        }
        self.activity_descs[index] = text.to_owned();
    }

    fn set_club_desc(&mut self, index: usize, text: &str) {
        if self.club_descs.len() <= index {
            self.club_descs.resize(index + 1, String::new());
        }
        self.club_descs[index] = text.to_owned();
    }
}

fn lerp_vector3(a: Vector3, b: Vector3, t: f32) -> Vector3 {
    Vector3::new(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_window() -> ClubWindow {
        let mut window = ClubWindow::new();
        window.club_names = vec![
            String::new(),
            "Cooking Club".to_owned(),
            "Drama Club".to_owned(),
        ];
        window.club_descs = vec![
            String::new(),
            "A place to @cook@ together.".to_owned(),
            String::new(),
        ];
        window.activity_descs = vec![String::new(); 9];
        window
    }

    fn input() -> ClubWindowInput {
        ClubWindowInput {
            delta_time: 0.1,
            ..Default::default()
        }
    }

    #[test]
    fn start_applies_eighties_descriptions_and_the_atmosphere_quirk() {
        let mut window = test_window();
        window.start(false, 0.85, "low", "med");
        assert_eq!(window.activity_descs[7], "low");

        // `<= 0.9` catches the 0.75 case, so the medium description is never
        // used by the original.
        let mut window = test_window();
        window.start(false, 0.75, "low", "med");
        assert_eq!(window.activity_descs[7], "low");

        let mut window = test_window();
        window.start(true, 0.95, "low", "med");
        assert_eq!(window.activity_descs[7], EIGHTIES_PHOTO_ACTIVITY_DESC);
        assert_eq!(window.club_descs[7], EIGHTIES_PHOTO_CLUB_DESC);
        assert_eq!(window.activity_descs[8], EIGHTIES_SCIENCE_ACTIVITY_DESC);
        assert_eq!(window.club_descs[8], EIGHTIES_SCIENCE_CLUB_DESC);
    }

    #[test]
    fn update_window_builds_the_join_prompt() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        let prompt = window.update_window();

        assert_eq!(prompt.club_name, "Cooking Club");
        assert_eq!(prompt.club_desc, "A place to \ncook\n together.");
        assert_eq!(prompt.buttons, vec!["Accept", "Refuse", "More Info"]);
        assert_eq!(prompt.bottom_label, "Will you join the Cooking Club?");
        assert!(window.window_open);
        assert!(window.info_visible);
        assert!(!window.warning_visible);
        assert_eq!(window.timer, 0.0);
    }

    #[test]
    fn update_window_builds_the_activity_and_quit_prompts() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.activity = true;
        let prompt = window.update_window();
        assert_eq!(prompt.buttons, vec!["Yes", "No"]);
        assert_eq!(
            prompt.bottom_label,
            "Will you participate in club activities?"
        );

        window.activity = false;
        window.quitting = true;
        let prompt = window.update_window();
        assert_eq!(prompt.buttons, vec!["Confirm", "Deny"]);
        assert_eq!(prompt.bottom_label, "Will you quit the Cooking Club?");
    }

    #[test]
    fn joining_closes_the_window_and_requests_the_benefit() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.update_window();
        window.timer = 0.6;

        let out = window.update(&ClubWindowInput {
            xbox_a: true,
            weekday: DayOfWeek::Friday,
            ..input()
        });

        assert_eq!(out.action, ClubWindowAction::Join);
        assert!(out.activate_benefit);
        assert!(out.club_activity_reminder);
        assert_eq!(
            out.target_interaction,
            Some(StudentInteractionType::ClubJoin)
        );
        assert_eq!(out.target_talk_timer, 100.0);
        assert_eq!(out.target_club_phase, 2);
        assert!(out.close_window);
        assert_eq!(out.time_scale, 1.0);
        assert!(!window.window_open);
    }

    #[test]
    fn refusing_uses_club_phase_three() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.update_window();
        window.timer = 0.6;

        let out = window.update(&ClubWindowInput {
            xbox_b: true,
            ..input()
        });

        assert_eq!(out.action, ClubWindowAction::RefuseJoin);
        assert_eq!(out.target_club_phase, 3);
        assert!(!out.activate_benefit);
        assert!(!window.window_open);
    }

    #[test]
    fn confirming_a_quit_deactivates_the_benefit() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.quitting = true;
        window.update_window();
        window.timer = 0.6;

        let out = window.update(&ClubWindowInput {
            xbox_a: true,
            ..input()
        });

        assert_eq!(out.action, ClubWindowAction::Quit);
        assert!(out.deactivate_benefit);
        assert!(out.quit_club);
        assert!(out.update_booths);
        assert!(!window.quitting);
    }

    #[test]
    fn confirming_an_activity_reports_the_interaction() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.activity = true;
        window.update_window();
        window.timer = 0.6;

        let out = window.update(&ClubWindowInput {
            xbox_a: true,
            ..input()
        });
        assert_eq!(out.action, ClubWindowAction::Activity);
        assert_eq!(
            out.target_interaction,
            Some(StudentInteractionType::ClubActivity)
        );
        assert_eq!(out.target_club_phase, 2);
    }

    #[test]
    fn x_toggles_the_warning_without_closing_the_window() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.update_window();
        window.timer = 0.6;

        let out = window.update(&ClubWindowInput {
            xbox_x: true,
            ..input()
        });
        assert!(out.warning_visible);
        assert!(!out.info_visible);
        assert!(window.window_open);

        let out = window.update(&ClubWindowInput {
            xbox_x: true,
            ..input()
        });
        assert!(!out.warning_visible);
        assert!(out.info_visible);
    }

    #[test]
    fn the_window_pauses_the_game_only_after_half_a_second() {
        let mut window = test_window();
        window.club = ClubType::Cooking;
        window.update_window();

        let out = window.update(&ClubWindowInput {
            delta_time: 0.2,
            ..Default::default()
        });
        assert_eq!(out.time_scale, 1.0);

        window.timer = 0.6;
        let out = window.update(&ClubWindowInput {
            delta_time: 0.1,
            ..Default::default()
        });
        assert_eq!(out.time_scale, 0.0001);
    }

    #[test]
    fn the_activity_window_lerps_in_and_out() {
        let mut window = test_window();
        window.performing_activity = true;
        let out = window.update(&ClubWindowInput {
            delta_time: 0.1,
            ..Default::default()
        });
        assert_eq!(out.activity_window_scale, Vector3::new(1.0, 1.0, 1.0));

        window.performing_activity = false;
        let out = window.update(&ClubWindowInput {
            delta_time: 0.01,
            ..Default::default()
        });
        assert!((out.activity_window_scale.x - 0.9).abs() < 1e-6);

        let out = window.update(&ClubWindowInput {
            delta_time: 0.1,
            ..Default::default()
        });
        assert_eq!(out.activity_window_scale, Vector3::ZERO);
    }
}
