//! Startup coroutine and frame updates for the resolution menu in build scene zero.

mod settings;
mod shortcuts;

pub use settings::GraphicsOptions;
pub use shortcuts::ShortcutInput;

use std::{error::Error, fmt, path::Path};

use crate::{
    enums::InputDeviceType,
    globals::{game_globals, option_globals},
    math::{lerp, move_towards, Color, Vector3},
    names::scene_names,
};
use shortcuts::Shortcuts;

const SIZES: [(i32, i32); 5] = [
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];
const QUALITIES: [&str; 6] = [
    "Max Quality",
    "Max (1/2 Res Textures)",
    "Low Quality",
    "Low (1/2 Res Textures)",
    "Low (1/4 Res Textures)",
    "Low (1/8 Res Textures)",
];

/// Display values observed from the engine on this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenState {
    pub width: i32,
    pub height: i32,
    pub fullscreen: bool,
}

const START_WINDOW: ScreenState = ScreenState {
    width: 1280,
    height: 720,
    fullscreen: false,
};

#[derive(Debug)]
pub struct ResolutionStartup {
    pub window: ScreenState,
    pub cursor_visible: bool,
    pub culture: &'static str,
    pub graphics: GraphicsOptions,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidQualityIndex(pub usize);

impl fmt::Display for InvalidQualityIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "quality index {} is outside the menu's six presets",
            self.0
        )
    }
}

impl Error for InvalidQualityIndex {}

#[derive(Debug, Clone, Copy, Default)]
pub struct ResolutionInput {
    pub down: bool,
    pub up: bool,
    pub right: bool,
    pub left: bool,
    pub confirm_released: bool,
    pub shortcuts: ShortcutInput,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResolutionAction {
    SetResolution {
        width: i32,
        height: i32,
        fullscreen: bool,
    },
    SetQuality {
        index: usize,
        apply_expensive_changes: bool,
    },
    SelectConfirmClip,
    PlayAudio,
    LoadScene(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ResolutionLabels {
    pub size: String,
    pub fullscreen: &'static str,
    pub quality: &'static str,
}

#[derive(Debug, Clone, Copy)]
enum StartPhase {
    FirstFrame,
    WaitingOneFrame,
    Finished,
}

#[derive(Debug)]
pub struct ResolutionMenu {
    start_phase: StartPhase,
    row: usize,
    size_index: usize,
    quality_index: usize,
    fullscreen: bool,
    fading_out: bool,
    alpha: f32,
    pub darkness: Color,
    pub highlight: Vector3,
    pub debug_menu_visible: bool,
    labels: ResolutionLabels,
    shortcuts: Shortcuts,
}

impl Default for ResolutionMenu {
    fn default() -> Self {
        Self {
            start_phase: StartPhase::FirstFrame,
            row: 4,
            size_index: 0,
            quality_index: 0,
            fullscreen: false,
            fading_out: false,
            alpha: 1.0,
            darkness: Color::new(1.0, 1.0, 1.0, 0.0),
            highlight: Vector3::new(-307.5, -150.0, 0.0),
            debug_menu_visible: true,
            labels: ResolutionLabels {
                size: "XXXX x XXXX".into(),
                fullscreen: "Yes",
                quality: QUALITIES[1],
            },
            shortcuts: Shortcuts::default(),
        }
    }
}

impl ResolutionMenu {
    /// Poll independently of Update, at most once per engine frame. The first
    /// poll yields. The next applies startup once using the observed quality.
    /// An invalid quality can be corrected and retried before settings are changed.
    pub fn poll_start(
        &mut self,
        streaming_assets: &Path,
        engine_quality: usize,
    ) -> Result<Option<ResolutionStartup>, InvalidQualityIndex> {
        match self.start_phase {
            StartPhase::FirstFrame => {
                self.start_phase = StartPhase::WaitingOneFrame;
                return Ok(None);
            }
            StartPhase::Finished => return Ok(None),
            StartPhase::WaitingOneFrame => {}
        }
        let quality = QUALITIES
            .get(engine_quality)
            .ok_or(InvalidQualityIndex(engine_quality))?;
        settings::apply_settings_file(streaming_assets);
        self.fullscreen = false;
        option_globals::set_resolution_id(0);
        self.size_index = 0;
        self.darkness = Color::WHITE;
        self.labels.size = format!("{} x {}", START_WINDOW.width, START_WINDOW.height);
        self.labels.fullscreen = "No";
        // Start reads the engine preset for the label. The menu cursor has its own index.
        self.labels.quality = quality;
        self.start_phase = StartPhase::Finished;
        Ok(Some(ResolutionStartup {
            window: START_WINDOW,
            cursor_visible: false,
            culture: "en-us",
            graphics: settings::reset_graphics(),
        }))
    }

    pub fn selected_row(&self) -> usize {
        self.row
    }

    pub fn labels(&self) -> &ResolutionLabels {
        &self.labels
    }

    /// Run each active frame, including during startup and fades. Apply commands
    /// in order, and stop polling the instance when its scene is unloaded.
    pub fn update(
        &mut self,
        input: ResolutionInput,
        screen: ScreenState,
        device: InputDeviceType,
        delta_time: f32,
    ) -> Vec<ResolutionAction> {
        use ResolutionAction::*;

        let mut actions = Vec::new();
        let target_alpha = if self.fading_out { 1.0 } else { 0.0 };
        self.alpha = move_towards(self.alpha, target_alpha, delta_time * 2.0);
        if self.fading_out && self.alpha > 0.999 {
            game_globals::set_last_input_type(device as i32);
            actions.push(LoadScene(scene_names::DISCLAIMER_SCENE));
        }
        self.darkness.a = self.alpha;
        if self.alpha == 0.0 {
            if input.down {
                self.row = self.row % 4 + 1;
                actions.push(PlayAudio);
            }
            if input.up {
                self.row = (self.row + 2) % 4 + 1;
                actions.push(PlayAudio);
            }
            match self.row {
                1 if input.right || input.left => {
                    self.size_index = cycle(self.size_index, SIZES.len(), input.right);
                    let (width, height) = SIZES[self.size_index];
                    actions.push(SetResolution {
                        width,
                        height,
                        fullscreen: screen.fullscreen,
                    });
                    self.labels.size = format!("{width} x {height}");
                    option_globals::set_resolution_id(self.size_index as i32);
                    actions.push(PlayAudio);
                }
                2 if input.right || input.left => {
                    self.fullscreen = !self.fullscreen;
                    self.labels.fullscreen = if self.fullscreen { "Yes" } else { "No" };
                    actions.push(SetResolution {
                        width: screen.width,
                        height: screen.height,
                        fullscreen: self.fullscreen,
                    });
                    actions.push(PlayAudio);
                }
                3 if input.right || input.left => {
                    self.quality_index = cycle(self.quality_index, QUALITIES.len(), input.right);
                    self.labels.quality = QUALITIES[self.quality_index];
                    actions.push(SetQuality {
                        index: self.quality_index,
                        apply_expensive_changes: true,
                    });
                    actions.push(PlayAudio);
                }
                4 if input.confirm_released => {
                    self.darkness = Color::CLEAR;
                    self.fading_out = true;
                    actions.extend([SelectConfirmClip, PlayAudio]);
                }
                _ => {}
            }
        }
        let t = 10.0 * delta_time;
        self.highlight = Vector3::new(
            lerp(self.highlight.x, -307.5, t),
            lerp(self.highlight.y, (250 - self.row as i32 * 100) as f32, t),
            lerp(self.highlight.z, 0.0, t),
        );
        self.debug_menu_visible = self.shortcuts.update(input.shortcuts, &mut actions);
        actions
    }
}

fn cycle(index: usize, count: usize, forward: bool) -> usize {
    if forward {
        (index + 1) % count
    } else {
        (index + count - 1) % count
    }
}
