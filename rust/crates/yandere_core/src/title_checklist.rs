//! Progress, navigation, and reset confirmation in the title screen's content checklist.

pub mod grid;

use crate::{globals::option_globals, prefs};
use grid::{ChecklistGrid, ChecklistZoom, GridInput, IconTransform, ZoomUpdate};

// Save order. HeadsHunted is the running counter for HeadHunter and has no image slot.
const PROGRESS_KEYS: [&str; 49] = [
    "Attack",
    "Befriend",
    "Betray",
    "Bully",
    "Burn",
    "Crush",
    "Drown",
    "Electrocute",
    "Expel",
    "Fan",
    "Frame",
    "Kidnap",
    "Matchmake",
    "MurderSuicide",
    "Poison",
    "Pool",
    "Push",
    "Reject",
    "Suicide",
    "DrivenToMurder",
    "HeadHunter",
    "PantyQueen",
    "RichGirl",
    "WeaponMaster",
    "HeadsHunted",
    "Alphabet",
    "Amai",
    "Dance",
    "Genocide",
    "Headmaster",
    "Journalist",
    "LifeNote",
    "Maid",
    "Mission",
    "Miyuki",
    "Basement",
    "Panther",
    "Selene",
    "SNAP",
    "Yakuza",
    "Yanvania",
    "Custom",
    "Delinquent",
    "Dream",
    "Explode",
    "Happy",
    "Maiden",
    "Robot",
    "S+",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetMode {
    Checklist,
    OtherPreferences,
}

impl ResetMode {
    fn apply(self, reset_popup: impl FnOnce()) {
        match self {
            Self::Checklist => {
                for key in PROGRESS_KEYS {
                    prefs::set_int(key, 0);
                }
                reset_popup();
            }
            Self::OtherPreferences => {
                let saved = PROGRESS_KEYS.map(prefs::get_int);
                prefs::delete_all();
                for (key, value) in PROGRESS_KEYS.into_iter().zip(saved) {
                    prefs::set_int(key, value);
                }
                option_globals::set_disable_scanlines(true);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChecklistInput {
    pub directions: GridInput,
    pub confirm: bool,
    pub reset: bool,
    pub back: bool,
    /// Press of the title screen's R shortcut.
    pub reset_other_preferences: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChecklistExit {
    /// Hide the prompt bar and return the title screen to phase 2 with speed zero.
    Title,
    /// Request the ResolutionScene after completing a reset.
    ResolutionScene,
}

#[derive(Debug, Default)]
pub struct ChecklistFrame {
    /// Populate and show the checklist prompts if the bar is currently hidden.
    pub show_prompts: bool,
    pub icon: Option<ZoomUpdate>,
    pub exit: Option<ChecklistExit>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Browsing,
    Reset { mode: ResetMode, confirmations: u8 },
    AtTitle,
}

pub struct TitleChecklist {
    revealed: Vec<usize>,
    grid: ChecklistGrid,
    zoom: ChecklistZoom,
    phase: Phase,
}

impl Default for TitleChecklist {
    /// Start on first activation in the title scene. The renderer replaces the
    /// textures at these one-based slots and keeps the scene defaults elsewhere.
    fn default() -> Self {
        let revealed = PROGRESS_KEYS
            .iter()
            .filter(|&&key| key != "HeadsHunted")
            .enumerate()
            .filter_map(|(i, key)| (prefs::get_int(key) == 1).then_some(i + 1))
            .collect();
        Self {
            revealed,
            grid: ChecklistGrid::default(),
            zoom: ChecklistZoom::Idle,
            phase: Phase::Browsing,
        }
    }
}

impl TitleChecklist {
    pub fn revealed_slots(&self) -> &[usize] {
        &self.revealed
    }

    /// Supplies the selected slot, highlight and scroll position. Apply scrolling
    /// on every active frame, including while an icon or reset dialog is open.
    pub fn grid(&self) -> &ChecklistGrid {
        &self.grid
    }

    /// Dialog type and number of lit confirmation blocks, from zero to ten.
    pub fn confirmation(&self) -> Option<(ResetMode, u8)> {
        match self.phase {
            Phase::Reset {
                mode,
                confirmations,
            } => Some((mode, confirmations)),
            _ => None,
        }
    }

    /// Re-enable the same component when the player returns from the title menu.
    pub fn reopen(&mut self) {
        if self.phase == Phase::AtTitle {
            self.phase = Phase::Browsing;
        }
    }

    /// Inputs are press edges. Resolve the selected icon's current local transform
    /// on demand, after navigation. Supply the persistent popup's reset_previous
    /// method via a closure, or an empty closure when the scene has no popup.
    pub fn update(
        &mut self,
        input: ChecklistInput,
        title_speed: f32,
        delta_time: f32,
        icon_for: impl FnOnce(usize) -> IconTransform,
        reset_popup: impl FnOnce(),
    ) -> ChecklistFrame {
        let mut frame = ChecklistFrame::default();
        if self.zoom != ChecklistZoom::Idle {
            let current = icon_for(self.grid.selected_slot());
            frame.icon = Some(self.zoom.update(current, false, input.back, delta_time));
            return frame;
        }

        match &mut self.phase {
            Phase::AtTitle => {}
            Phase::Reset {
                mode,
                confirmations,
            } => {
                if *confirmations == 10 {
                    return frame;
                }
                if input.confirm {
                    *confirmations += 1;
                    if *confirmations == 10 {
                        mode.apply(reset_popup);
                        frame.exit = Some(ChecklistExit::ResolutionScene);
                    }
                } else if input.back {
                    self.phase = Phase::Browsing;
                    frame.show_prompts = true;
                }
            }
            Phase::Browsing => {
                self.grid.navigate(input.directions);
                if title_speed > 3.0 {
                    frame.show_prompts = true;
                    if input.confirm {
                        let current = icon_for(self.grid.selected_slot());
                        frame.icon = Some(self.zoom.update(current, true, false, delta_time));
                    } else if input.reset {
                        self.phase = Phase::Reset {
                            mode: ResetMode::Checklist,
                            confirmations: 0,
                        };
                    } else if input.back {
                        self.phase = Phase::AtTitle;
                        frame.exit = Some(ChecklistExit::Title);
                    } else if input.reset_other_preferences {
                        self.phase = Phase::Reset {
                            mode: ResetMode::OtherPreferences,
                            confirmations: 0,
                        };
                    }
                }
            }
        }
        frame
    }
}
