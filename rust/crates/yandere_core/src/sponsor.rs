//! SponsorScript's timed panels and exit to the title screen.

pub mod layout;

use crate::{
    math::{clamp01, move_towards, set_widget_color_alpha},
    names::scene_names,
};

/// Playback settings serialized on the scene's sponsor controller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SponsorConfig {
    pub speed: f32,
    pub two_screens: bool,
}

impl Default for SponsorConfig {
    fn default() -> Self {
        Self {
            speed: 2.0,
            two_screens: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SponsorPhase {
    RevealFirst,
    FirstPanel,
    RevealSecond,
    SecondPanel,
    ExitFade,
}

#[derive(Debug)]
pub struct SponsorScreen {
    config: SponsorConfig,
    phase: SponsorPhase,
    timer: f32,
    overlay_alpha: f32,
    panel_alphas: [f32; 2],
}

impl SponsorConfig {
    /// Apply the scene's time scale to the host and initialize the white overlay
    /// and both panels before the first frame.
    pub fn start(self, set_time_scale: impl FnOnce(f32)) -> SponsorScreen {
        set_time_scale(1.0);
        SponsorScreen {
            config: self,
            phase: SponsorPhase::RevealFirst,
            timer: 0.0,
            overlay_alpha: 1.0,
            panel_alphas: [1.0, 0.0],
        }
    }
}

impl SponsorScreen {
    pub fn phase(&self) -> SponsorPhase {
        self.phase
    }

    pub fn overlay_alpha(&self) -> f32 {
        self.overlay_alpha
    }

    /// First and second NGUI panel, in display order.
    pub fn panel_alphas(&self) -> [f32; 2] {
        self.panel_alphas
    }

    /// Use scaled frame seconds and a new key press. One phase runs per frame.
    /// Stop updating this instance when the host unloads its scene.
    pub fn update(&mut self, delta_time: f32, any_key_down: bool) -> Option<&'static str> {
        self.timer += delta_time;
        let step = delta_time * self.config.speed;
        match self.phase {
            SponsorPhase::RevealFirst => {
                self.overlay_alpha = move_towards(self.overlay_alpha, 0.0, step);
                if self.overlay_alpha < 0.0001 {
                    self.phase = SponsorPhase::FirstPanel;
                }
            }
            SponsorPhase::FirstPanel | SponsorPhase::SecondPanel => {
                if any_key_down {
                    self.timer = 5.0;
                }
                if self.timer >= 5.0 {
                    let first = self.phase == SponsorPhase::FirstPanel;
                    let panel = if first { 0 } else { 1 };
                    let alpha = &mut self.panel_alphas[panel];
                    *alpha = clamp01(move_towards(*alpha, 0.0, step));
                    if *alpha < 0.0001 {
                        if first {
                            self.timer = 0.0;
                        }
                        self.phase = if first && self.config.two_screens {
                            SponsorPhase::RevealSecond
                        } else {
                            SponsorPhase::ExitFade
                        };
                    }
                }
            }
            SponsorPhase::RevealSecond => {
                let alpha = &mut self.panel_alphas[1];
                *alpha = clamp01(move_towards(*alpha, 1.0, step));
                if *alpha > 0.999 {
                    self.phase = SponsorPhase::SecondPanel;
                }
            }
            SponsorPhase::ExitFade => {
                self.overlay_alpha = move_towards(self.overlay_alpha, 1.0, step);
                if self.overlay_alpha > 0.999 {
                    set_widget_color_alpha(&mut self.overlay_alpha, 1.0);
                    return Some(scene_names::NEW_TITLE_SCENE);
                }
            }
        }
        None
    }
}
