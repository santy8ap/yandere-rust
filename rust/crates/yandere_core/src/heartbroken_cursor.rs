//! Engine-independent port of `HeartbrokenCursorScript`.
//!
//! Source evidence: `decompiled/rea/heartbroken_cursor_script/` for
//! Assembly-CSharp SHA-256 `ba1cad558f9a7661e7e8da093cf071d9ecca313beab3d2ab96134a2a7c3708a4`.

use serde::{Deserialize, Serialize};

use crate::math::{Vector3, lerp, move_towards};

/// Engine commands emitted by the ported script. The Bevy adapter executes
/// them; the core state machine remains deterministic and testable.
#[derive(Clone, Debug, PartialEq)]
pub enum CursorCommand {
    SetTimeScale(f32),
    SetContinueAlpha(f32),
    SetJukeboxActive(bool),
    DropWeapon { slot: usize },
    PlayMoveSound,
    PlaySelectSound,
    SetHeartbrokenNearClip(f32),
    SetShoulderCameraEnabled(bool),
    SetYandereLayer(i32),
    InitializeCracks,
    SetHeartbrokenFrozen(bool),
    DarkenHeartbroken,
    PlayCrackSound(i32),
    PlaySnapTwitch { twitch_id: i32, cross_fade: bool },
    ApplySnapCameraTwitch,
    SetCrackActive { index: usize, active: bool },
    SetCrackFill { index: usize, fill: f32 },
    BeginSnapSequence,
    PlayGlassShatter,
    PlayReverseHit,
    AdvanceSnapCameraAndFilters { speed: f32 },
    FinishSnapSequence,
    PlaySnapStatic,
    PlaySnapMusic,
    SetCursorEnabled(bool),
    StopMyAudio,
    DarkenAllStudents,
    SnapSomeStudents,
    OpenSomeDoors,
    SetCursorLocalPosition(Vector3),
    SetDarknessLocalPosition(Vector3),
    SetGameOverMusicVolume(f32),
    SetHeartbrokenVolume(f32),
    SetDarknessAlpha(f32),
    SetJournalistActive(bool),
    Log(String),
    SetPlayerPref { key: String, value: i32 },
    LoadSaveData { profile: i32, slot: i32 },
    LoadSavePrefs { profile: i32, slot: i32 },
    SetStudentDead { student_id: i32, dead: bool },
    SetStudentDying { student_id: i32, dying: bool },
    SetFemaleUniform(i32),
    SetMaleUniform(i32),
    SetDebug(bool),
    LoadScene(String),
    LoadSceneByIndex(i32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartContext {
    pub student_manager_present: bool,
    /// Original weapon slots 1 and 2; `Some(1)` is the droppable weapon type.
    pub weapon_types: [Option<i32>; 2],
    pub most_recent_slot: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResetWeekContext {
    pub profile: i32,
    pub week: i32,
    pub female_uniform: i32,
    pub male_uniform: i32,
    pub save_exists: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateContext {
    pub delta_time: f32,
    pub cursor_position: Vector3,
    pub game_over_music_volume: f32,
    pub heartbroken_volume: f32,
    pub darkness_alpha: f32,
    pub heartbroken_near_clip: f32,
    /// Validated Unity `Random.Range(0, 3)` result, distinct from the last crack.
    pub random_crack_sound: i32,
    /// Validated inactive crack index in `1..Cracks.len()`.
    pub random_crack_object: usize,
    pub audio_is_reverse_hit: bool,
    pub tapped_down: bool,
    pub tapped_up: bool,
    pub confirm: bool,
    pub second_option_alpha: f32,
    pub most_recent_slot: i32,
    pub profile: i32,
    pub gardening_closed_before: bool,
    pub gardening_closed_after: bool,
    pub npcs_total: i32,
    pub loaded_level: i32,
    pub reset_week: ResetWeekContext,
    pub dying_students: Vec<bool>,
    pub my_label_alpha: f32,
}

impl Default for UpdateContext {
    fn default() -> Self {
        Self {
            delta_time: 0.0,
            cursor_position: Vector3::ZERO,
            game_over_music_volume: 0.0,
            heartbroken_volume: 0.0,
            darkness_alpha: 0.0,
            heartbroken_near_clip: 1.0,
            random_crack_sound: 1,
            random_crack_object: 1,
            audio_is_reverse_hit: false,
            tapped_down: false,
            tapped_up: false,
            confirm: false,
            second_option_alpha: 0.0,
            most_recent_slot: 0,
            profile: 0,
            gardening_closed_before: false,
            gardening_closed_after: false,
            npcs_total: 0,
            loaded_level: 0,
            reset_week: ResetWeekContext::default(),
            dying_students: Vec::new(),
            my_label_alpha: 1.0,
        }
    }
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeartbrokenCursorScript {
    // Unity object and component references stay as opaque engine handles.
    pub SnappedYandere: Option<usize>,
    pub StudentManager: Option<usize>,
    pub InputManager: Option<usize>,
    pub Heartbroken: Option<usize>,
    pub Vibrations: Vec<usize>,
    pub CursorSprite: Option<usize>,
    pub Darkness: Option<usize>,
    pub SelectSound: Option<usize>,
    pub MoveSound: Option<usize>,
    pub MyAudio: Option<usize>,
    pub Continue: Option<usize>,
    pub MyLabel: Option<usize>,
    pub FPS: Option<usize>,
    pub LoveSick: bool,
    pub FadeOut: bool,
    pub Nudge: bool,
    pub CracksSpawned: i32,
    pub Selected: i32,
    pub Options: i32,
    pub LastRandomCrack: i32,
    pub RandomCrack: i32,
    pub HeartbrokenFilter: Option<usize>,
    pub MainFilter: Option<usize>,
    pub HeartbrokenCamera: Option<usize>,
    pub GameOverMusic: Option<usize>,
    pub SnapStatic: Option<usize>,
    pub SnapMusic: Option<usize>,
    pub GlassShatter: Option<usize>,
    pub ReverseHit: Option<usize>,
    pub CrackSound: Vec<usize>,
    pub ShatterPrefab: Option<usize>,
    pub SNAPLetters: Option<usize>,
    pub SnapUICamera: Option<usize>,
    pub SNAPPanel: Option<usize>,
    pub Background: Vec<usize>,
    pub CrackMeshes: Vec<usize>,
    pub Cracks: Vec<usize>,
    pub CracksTier1: Vec<usize>,
    pub CracksTier2: Vec<usize>,
    pub CracksTier3: Vec<usize>,
    pub CracksTier4: Vec<usize>,
    pub BlackTexture: Option<usize>,
    pub SnapDestination: Option<usize>,
    pub SnapFocus: Option<usize>,
    pub SnapPOV: Option<usize>,
    pub BefriendBetrayMission: bool,
    pub SnapSequence: bool,
    pub ReloadScene: bool,
    pub NeverSnap: bool,
    pub SnapTimer: f32,
    pub Speed: f32,
    pub TwitchID: i32,
}

impl Default for HeartbrokenCursorScript {
    fn default() -> Self {
        // Reference/value defaults plus HeartbrokenCursorScript..ctor (0x06001bed).
        Self {
            SnappedYandere: None,
            StudentManager: None,
            InputManager: None,
            Heartbroken: None,
            Vibrations: Vec::new(),
            CursorSprite: None,
            Darkness: None,
            SelectSound: None,
            MoveSound: None,
            MyAudio: None,
            Continue: None,
            MyLabel: None,
            FPS: None,
            LoveSick: false,
            FadeOut: false,
            Nudge: false,
            CracksSpawned: 0,
            Selected: 1,
            Options: 5,
            LastRandomCrack: 0,
            RandomCrack: 0,
            HeartbrokenFilter: None,
            MainFilter: None,
            HeartbrokenCamera: None,
            GameOverMusic: None,
            SnapStatic: None,
            SnapMusic: None,
            GlassShatter: None,
            ReverseHit: None,
            CrackSound: Vec::new(),
            ShatterPrefab: None,
            SNAPLetters: None,
            SnapUICamera: None,
            SNAPPanel: None,
            Background: Vec::new(),
            CrackMeshes: Vec::new(),
            Cracks: Vec::new(),
            CracksTier1: Vec::new(),
            CracksTier2: Vec::new(),
            CracksTier3: Vec::new(),
            CracksTier4: Vec::new(),
            BlackTexture: None,
            SnapDestination: None,
            SnapFocus: None,
            SnapPOV: None,
            BefriendBetrayMission: false,
            SnapSequence: false,
            ReloadScene: false,
            NeverSnap: false,
            SnapTimer: 0.0,
            Speed: 0.0,
            TwitchID: 0,
        }
    }
}

impl HeartbrokenCursorScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of the interactive portion of `Update` (0x06001beb).
    pub fn update(&mut self, context: UpdateContext) -> Vec<CursorCommand> {
        let was_fading_out = self.FadeOut;
        let mut commands = Vec::new();

        let target_y = 255.0 - self.Selected as f32 * 50.0;
        let mut position = Vector3::new(
            context.cursor_position.x,
            lerp(
                context.cursor_position.y,
                target_y,
                context.delta_time * 10.0,
            ),
            context.cursor_position.z,
        );
        commands.push(CursorCommand::SetCursorLocalPosition(position));

        let music_target = if self.Selected == 5 { 0.0 } else { 1.0 };
        commands.push(CursorCommand::SetGameOverMusicVolume(move_towards(
            context.game_over_music_volume,
            music_target,
            context.delta_time * 0.5,
        )));

        if !self.FadeOut && context.my_label_alpha >= 1.0 {
            if context.tapped_down {
                self.Selected += 1;
                if self.Selected > self.Options {
                    self.Selected = 1;
                }
                commands.push(CursorCommand::PlayMoveSound);
            }
            if context.tapped_up {
                self.Selected -= 1;
                if self.Selected < 1 {
                    self.Selected = self.Options;
                }
                commands.push(CursorCommand::PlayMoveSound);
            }

            commands.push(CursorCommand::SetContinueAlpha(if self.Selected == 5 {
                0.0
            } else {
                1.0
            }));

            if context.confirm {
                self.Nudge = true;
                if self.Selected != 5 {
                    commands.push(CursorCommand::PlaySelectSound);
                    let can_fade_out = self.Selected == 1
                        || self.Selected == 4
                        || (self.Selected == 2 && context.second_option_alpha == 1.0)
                        || (self.Selected == 3 && context.most_recent_slot > 0);
                    if can_fade_out {
                        commands.push(CursorCommand::SetDarknessLocalPosition(Vector3::new(
                            0.0, 0.0, -99.0,
                        )));
                        self.FadeOut = true;
                    }
                } else {
                    let near_clip = context.heartbroken_near_clip - 0.10000000149011612;
                    commands.push(CursorCommand::SetHeartbrokenNearClip(near_clip));
                    if near_clip <= 0.0 {
                        commands.push(CursorCommand::SetHeartbrokenNearClip(0.009999999776482582));
                    }
                    commands.push(CursorCommand::SetShoulderCameraEnabled(false));

                    let first_crack = self.CracksSpawned == 0;
                    if first_crack {
                        commands.extend([
                            CursorCommand::SetYandereLayer(5),
                            CursorCommand::InitializeCracks,
                            CursorCommand::SetHeartbrokenFrozen(true),
                        ]);
                    }

                    if self.CracksSpawned < 17 {
                        commands.push(CursorCommand::DarkenHeartbroken);
                        debug_assert!((0..3).contains(&context.random_crack_sound));
                        debug_assert_ne!(context.random_crack_sound, self.LastRandomCrack);
                        self.RandomCrack = context.random_crack_sound;
                        self.LastRandomCrack = self.RandomCrack;
                        commands.push(CursorCommand::PlayCrackSound(self.RandomCrack));

                        self.TwitchID += 1;
                        if self.TwitchID > 5 {
                            self.TwitchID = 0;
                        }
                        commands.extend([
                            CursorCommand::PlaySnapTwitch {
                                twitch_id: self.TwitchID,
                                cross_fade: first_crack,
                            },
                            CursorCommand::ApplySnapCameraTwitch,
                        ]);

                        debug_assert!(context.random_crack_object >= 1);
                        debug_assert!(context.random_crack_object < self.Cracks.len());
                        commands.push(CursorCommand::SetCrackActive {
                            index: context.random_crack_object,
                            active: true,
                        });
                        self.CracksSpawned += 1;

                        if self.NeverSnap && self.CracksSpawned == 16 {
                            while self.CracksSpawned > 0 {
                                commands.push(CursorCommand::SetCrackActive {
                                    index: self.CracksSpawned as usize,
                                    active: false,
                                });
                                self.CracksSpawned -= 1;
                            }
                        }

                        commands.extend([
                            CursorCommand::SnapSomeStudents,
                            CursorCommand::OpenSomeDoors,
                        ]);
                    } else {
                        for index in 1..self.Cracks.len() {
                            commands.push(CursorCommand::SetCrackFill {
                                index,
                                fill: 0.42500001192092896,
                            });
                            commands.push(CursorCommand::SetCrackActive {
                                index,
                                active: false,
                            });
                        }
                        self.CracksSpawned = 0;
                        self.SnapSequence = true;
                        commands.extend([
                            // The adapter applies the presentation setup in IL_0657–IL_0a4c.
                            CursorCommand::BeginSnapSequence,
                            CursorCommand::PlayGlassShatter,
                            CursorCommand::SetTimeScale(0.5),
                            CursorCommand::SnapSomeStudents,
                            CursorCommand::OpenSomeDoors,
                            CursorCommand::DarkenAllStudents,
                            CursorCommand::SetHeartbrokenNearClip(0.009999999776482582),
                        ]);
                    }
                }
            }
        }

        if !was_fading_out && self.SnapSequence {
            self.SnapTimer += context.delta_time;
            if self.SnapTimer > 9.0 {
                commands.extend([
                    // Includes layer 13, camera restoration and CanMove = true.
                    CursorCommand::FinishSnapSequence,
                    CursorCommand::PlaySnapStatic,
                    CursorCommand::PlaySnapMusic,
                    CursorCommand::SetCursorEnabled(false),
                    CursorCommand::StopMyAudio,
                    CursorCommand::Log(
                        "The player now has control over Yandere-chan again.".into(),
                    ),
                ]);
            } else if self.SnapTimer > 2.0 {
                if !context.audio_is_reverse_hit {
                    commands.push(CursorCommand::PlayReverseHit);
                }
                commands.push(CursorCommand::SetTimeScale(1.0));
                self.Speed += context.delta_time * 0.5;
                commands.push(CursorCommand::AdvanceSnapCameraAndFilters { speed: self.Speed });
            }
        }

        if was_fading_out {
            commands.push(CursorCommand::SetHeartbrokenVolume(
                context.heartbroken_volume - context.delta_time,
            ));
            let darkness_alpha = context.darkness_alpha + context.delta_time;
            commands.push(CursorCommand::SetDarknessAlpha(darkness_alpha));

            if darkness_alpha >= 1.0 {
                match self.Selected {
                    1 => {
                        if self.ReloadScene {
                            commands.push(CursorCommand::SetDebug(false));
                            commands.push(CursorCommand::LoadSceneByIndex(context.loaded_level));
                        } else {
                            for student_id in 0..context.npcs_total {
                                if context
                                    .dying_students
                                    .get(student_id as usize)
                                    .copied()
                                    .unwrap_or(false)
                                {
                                    commands.push(CursorCommand::SetStudentDying {
                                        student_id,
                                        dying: false,
                                    });
                                }
                            }
                            commands.push(CursorCommand::LoadScene("LoadingScene".into()));
                        }
                    }
                    2 => {
                        if self.ReloadScene {
                            commands.push(CursorCommand::LoadScene("HomeScene".into()));
                        } else {
                            commands.extend(self.reset_week(context.reset_week));
                        }
                    }
                    3 => {
                        if self.BefriendBetrayMission {
                            commands.push(CursorCommand::LoadScene("NewTitleScene".into()));
                        } else {
                            commands.extend([
                                CursorCommand::SetPlayerPref {
                                    key: "LoadingSave".into(),
                                    value: 1,
                                },
                                CursorCommand::SetPlayerPref {
                                    key: "SaveSlot".into(),
                                    value: context.most_recent_slot,
                                },
                                CursorCommand::Log(format!(
                                    "Before loading, ClubGlobals.GetClubClosed(ClubType.Gardening) was: {}",
                                    if context.gardening_closed_before { "True" } else { "False" }
                                )),
                                CursorCommand::LoadSavePrefs {
                                    profile: context.profile,
                                    slot: context.most_recent_slot,
                                },
                                CursorCommand::Log(format!(
                                    "After loading, ClubGlobals.GetClubClosed(ClubType.Gardening) is: {}",
                                    if context.gardening_closed_after { "True" } else { "False" }
                                )),
                            ]);
                            for student_id in 0..context.npcs_total {
                                if context
                                    .dying_students
                                    .get(student_id as usize)
                                    .copied()
                                    .unwrap_or(false)
                                {
                                    commands.push(CursorCommand::SetStudentDying {
                                        student_id,
                                        dying: false,
                                    });
                                }
                            }
                            commands.push(CursorCommand::LoadScene("LoadingScene".into()));
                        }
                    }
                    4 => commands.push(CursorCommand::LoadScene("NewTitleScene".into())),
                    _ => {}
                }
            }
        }

        if self.Nudge {
            position.x += context.delta_time * 250.0;
            if position.x > -225.0 {
                position.x = -225.0;
                self.Nudge = false;
            }
        } else {
            position.x -= context.delta_time * 250.0;
            if position.x < -250.0 {
                position.x = -250.0;
            }
        }
        commands.push(CursorCommand::SetCursorLocalPosition(position));
        commands
    }

    /// Port of `Start` (0x06001bea), with Unity effects returned as commands.
    pub fn start(&self, context: StartContext) -> Vec<CursorCommand> {
        let mut commands = vec![
            CursorCommand::SetTimeScale(1.0),
            CursorCommand::SetContinueAlpha(0.0),
        ];

        if context.student_manager_present {
            commands.push(CursorCommand::SetJukeboxActive(false));
            for (index, weapon_type) in context.weapon_types.into_iter().enumerate() {
                if weapon_type == Some(1) {
                    commands.push(CursorCommand::DropWeapon { slot: index + 1 });
                }
            }
            commands.push(CursorCommand::SetJournalistActive(false));
        }

        commands.push(CursorCommand::Log(format!(
            "Here, at the Heartbroken screen, GameGlobals.MostRecentSlot is: {}",
            context.most_recent_slot
        )));
        commands
    }

    /// Port of `ResetWeek` (0x06001bec). The fixed reset slot is 11.
    pub fn reset_week(&self, context: ResetWeekContext) -> Vec<CursorCommand> {
        const SLOT: i32 = 11;
        let mut commands = Vec::new();

        if context.save_exists {
            commands.push(CursorCommand::LoadSaveData {
                profile: context.profile,
                slot: SLOT,
            });
            commands.push(CursorCommand::LoadSavePrefs {
                profile: context.profile,
                slot: SLOT,
            });
            commands.push(CursorCommand::Log(format!(
                "Successfully loaded the save in Slot #{SLOT}"
            )));
        } else {
            commands.push(CursorCommand::Log(format!(
                "Attempted to load a save from Slot #{SLOT}, but apparently it didn't exist."
            )));
        }

        let rival_id = 10 + context.week;
        commands.extend([
            CursorCommand::SetStudentDead {
                student_id: rival_id,
                dead: false,
            },
            CursorCommand::SetStudentDying {
                student_id: rival_id,
                dying: false,
            },
            // Uniforms are captured before LoadData/LoadPrefs and restored after.
            CursorCommand::SetFemaleUniform(context.female_uniform),
            CursorCommand::SetMaleUniform(context.male_uniform),
            CursorCommand::LoadScene("CalendarScene".into()),
        ]);
        commands
    }
}
