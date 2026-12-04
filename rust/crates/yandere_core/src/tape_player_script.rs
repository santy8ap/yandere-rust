//! Engine-independent port of `TapePlayerScript` (0x0200053a).
//!
//! Evidence: `decompiled/rea/tape_player_script/` and
//! `decompiled/rea/tape_player_script_evidence.json` for Assembly-CSharp
//! SHA-256 `ba1cad558f9a7661e7e8da093cf071d9ecca313beab3d2ab96134a2a7c3708a4`.

use serde::{Deserialize, Serialize};

use crate::math::{move_towards, Vector3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapePlayerObject {
    Tape,
    TapePlayer,
    TaskTapePlayer,
    MenuTimeBar,
    MenuList,
    NoteWindow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapePlayerComponent {
    Prompt,
    YandereHeartCamera,
    YandereRpgCamera,
    TapePlayerCamera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapePlayerTransform {
    Roll0,
    Roll1,
    FFButton,
    RWButton,
}

/// Unity mutations emitted in their original CIL order for an engine adapter.
#[derive(Clone, Debug, PartialEq)]
pub enum TapePlayerCommand {
    SetActive {
        object: TapePlayerObject,
        active: bool,
    },
    SetEnabled {
        component: TapePlayerComponent,
        enabled: bool,
    },
    SetPromptText {
        index: usize,
        text: String,
    },
    SetPromptLabel {
        index: usize,
        text: String,
    },
    SetMenuShow(bool),
    UpdateMenuLabels,
    SetYandereCanMove(bool),
    SetInventoryTapePlayer(bool),
    SetYandereHudAlpha(f32),
    SetTimeScale(f32),
    ClearPromptBarButtons,
    SetPromptBarLabel {
        index: usize,
        text: String,
    },
    CheckMenuSelection,
    SetPromptBarShow(bool),
    SetLocalEuler {
        target: TapePlayerTransform,
        value: Vector3,
    },
    HidePrompt,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapePlayerUpdateContext {
    /// `Prompt.Circle[0].fillAmount` read at IL_0000.
    pub prompt_circle0_fill: f32,
    /// `TapePlayerMenu.Show` read at IL_0190, after any selection callback.
    pub tape_player_menu_show: bool,
    pub roll0_euler: Vector3,
    pub roll1_euler: Vector3,
    pub ff_button_euler: Vector3,
    pub rw_button_euler: Vector3,
}

impl Default for TapePlayerUpdateContext {
    fn default() -> Self {
        Self {
            prompt_circle0_fill: 1.0,
            tape_player_menu_show: false,
            roll0_euler: Vector3::ZERO,
            roll1_euler: Vector3::ZERO,
            ff_button_euler: Vector3::ZERO,
            rw_button_euler: Vector3::ZERO,
        }
    }
}

/// The constructor only calls the `MonoBehaviour` base constructor, so every
/// field has its Rust zero/empty default. Unity references remain opaque IDs.
#[allow(non_snake_case)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TapePlayerScript {
    pub TapePlayerMenu: Option<usize>,
    pub PromptBar: Option<usize>,
    pub Yandere: Option<usize>,
    pub Prompt: Option<usize>,
    pub RWButton: Option<usize>,
    pub FFButton: Option<usize>,
    pub TapePlayerCamera: Option<usize>,
    pub Rolls: Vec<usize>,
    pub TaskTapePlayer: Option<usize>,
    pub NoteWindow: Option<usize>,
    pub Tape: Option<usize>,
    pub MelodyRecording: bool,
    pub FastForward: bool,
    pub Eighties: bool,
    pub Rewind: bool,
    pub Spin: bool,
    pub SpinSpeed: f32,
}

impl TapePlayerScript {
    /// Port of `.ctor` (0x06002451).
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `Start` (0x0600244f). `eighties` is `GameGlobals.Eighties`.
    pub fn start(&mut self, eighties: bool) -> Vec<TapePlayerCommand> {
        self.Eighties = eighties;
        let mut commands = vec![TapePlayerCommand::SetActive {
            object: TapePlayerObject::Tape,
            active: false,
        }];
        if self.Eighties {
            commands.extend([
                TapePlayerCommand::SetPromptText {
                    index: 0,
                    text: "Pick Up".into(),
                },
                TapePlayerCommand::SetPromptLabel {
                    index: 0,
                    text: "     Pick Up".into(),
                },
                TapePlayerCommand::HidePrompt,
                TapePlayerCommand::SetEnabled {
                    component: TapePlayerComponent::Prompt,
                    enabled: false,
                },
            ]);
        }
        commands
    }

    /// Port of `Update` (0x06002450).
    pub fn update(&mut self, context: TapePlayerUpdateContext) -> Vec<TapePlayerCommand> {
        let mut commands = Vec::new();
        if context.prompt_circle0_fill == 0.0 {
            if self.Eighties {
                commands.extend([
                    TapePlayerCommand::SetInventoryTapePlayer(true),
                    TapePlayerCommand::SetActive {
                        object: TapePlayerObject::TapePlayer,
                        active: false,
                    },
                    TapePlayerCommand::HidePrompt,
                    TapePlayerCommand::SetEnabled {
                        component: TapePlayerComponent::Prompt,
                        enabled: false,
                    },
                    TapePlayerCommand::SetActive {
                        object: TapePlayerObject::TaskTapePlayer,
                        active: true,
                    },
                ]);
            } else {
                use TapePlayerCommand::{
                    CheckMenuSelection, ClearPromptBarButtons, HidePrompt, SetActive, SetEnabled,
                    SetMenuShow, SetPromptBarLabel, SetPromptBarShow, SetTimeScale,
                    SetYandereCanMove, SetYandereHudAlpha, UpdateMenuLabels,
                };
                use TapePlayerComponent::{
                    Prompt, TapePlayerCamera, YandereHeartCamera, YandereRpgCamera,
                };
                use TapePlayerObject::{MenuList, MenuTimeBar, NoteWindow};

                commands.extend([
                    SetEnabled {
                        component: YandereHeartCamera,
                        enabled: false,
                    },
                    SetEnabled {
                        component: YandereRpgCamera,
                        enabled: false,
                    },
                    SetActive {
                        object: MenuTimeBar,
                        active: true,
                    },
                    SetActive {
                        object: MenuList,
                        active: true,
                    },
                    SetEnabled {
                        component: TapePlayerCamera,
                        enabled: true,
                    },
                    UpdateMenuLabels,
                    SetMenuShow(true),
                    SetActive {
                        object: NoteWindow,
                        active: false,
                    },
                    SetYandereCanMove(false),
                    SetYandereHudAlpha(0.0),
                    SetTimeScale(0.0001),
                    ClearPromptBarButtons,
                    SetPromptBarLabel {
                        index: 1,
                        text: "EXIT".into(),
                    },
                    SetPromptBarLabel {
                        index: 4,
                        text: "CHOOSE".into(),
                    },
                    SetPromptBarLabel {
                        index: 5,
                        text: "CATEGORY".into(),
                    },
                    CheckMenuSelection,
                    SetPromptBarShow(true),
                    HidePrompt,
                    SetEnabled {
                        component: Prompt,
                        enabled: false,
                    },
                ]);
            }
        }

        if context.tape_player_menu_show {
            if self.Spin {
                for (target, euler) in [
                    (TapePlayerTransform::Roll0, context.roll0_euler),
                    (TapePlayerTransform::Roll1, context.roll1_euler),
                ] {
                    commands.push(TapePlayerCommand::SetLocalEuler {
                        target,
                        value: Vector3::new(
                            euler.x,
                            euler.y + 0.01666666753590107 * 360.0 * self.SpinSpeed,
                            euler.z,
                        ),
                    });
                }
            }

            commands.push(TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::FFButton,
                value: Vector3::new(
                    move_towards(
                        context.ff_button_euler.x,
                        if self.FastForward { 6.25 } else { 0.0 },
                        1.6666666269302368,
                    ),
                    context.ff_button_euler.y,
                    context.ff_button_euler.z,
                ),
            });
            self.SpinSpeed = if self.FastForward { 2.0 } else { 1.0 };

            commands.push(TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::RWButton,
                value: Vector3::new(
                    move_towards(
                        context.rw_button_euler.x,
                        if self.Rewind { 6.25 } else { 0.0 },
                        1.6666666269302368,
                    ),
                    context.rw_button_euler.y,
                    context.rw_button_euler.z,
                ),
            });
            if self.Rewind {
                self.SpinSpeed = -2.0;
            }
        }
        commands
    }
}
