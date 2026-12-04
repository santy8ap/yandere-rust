//! HUD Part 2 - Remaining HUD components

use serde::{Deserialize, Serialize};
use crate::enums::ClubType;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectiveDisplay {
    pub current_objective: String,
    pub progress: f32,
    pub is_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HUD {
    pub sanity_meter: super::hud::SanityMeter,
    pub health_meter: super::hud::HealthMeter,
    pub bloodiness_meter: super::hud::BloodinessMeter,
    pub reputation_meter: super::hud::ReputationMeter,
    pub money_display: super::hud::MoneyDisplay,
    pub clock_display: super::hud::ClockDisplay,
    pub club_display: super::hud::ClubDisplay,
    pub objective_display: ObjectiveDisplay,
    pub prompt_bar: super::hud::PromptBar,
    pub subtitle_display: super::hud::SubtitleDisplay,
    pub mission_mode_display: super::hud::MissionModeDisplay,
    pub yandere_vision_indicator: bool,
    pub is_visible: bool,
}

impl HUD {
    pub fn new() -> Self {
        Self {
            sanity_meter: super::hud::SanityMeter { current: 100.0, max: 100.0, critical_threshold: 33.33, is_critical: false, heartbeat_timer: 0.0, blur_intensity: 0.0 },
            health_meter: super::hud::HealthMeter { current: 100.0, max: 100.0, is_low: false },
            bloodiness_meter: super::hud::BloodinessMeter { current: 0.0, max: 100.0, is_bloody: false, screen_intensity: 0.0 },
            reputation_meter: super::hud::ReputationMeter { value: 0.0, standing: super::hud::ReputationStanding::Neutral, pending: 0.0, marker_target: (0.0, 0.0) },
            money_display: super::hud::MoneyDisplay { amount: 0.0, show_animation: false, animation_timer: 0.0 },
            clock_display: super::hud::ClockDisplay { hour: 8, minute: 0, period: "AM".into(), day_name: "Monday".into(), week: 1 },
            club_display: super::hud::ClubDisplay { club: ClubType::None, is_leader: false, benefit: String::new() },
            objective_display: ObjectiveDisplay { current_objective: String::new(), progress: 0.0, is_active: false },
            prompt_bar: super::hud::PromptBar { prompts: Vec::new(), fade_timer: 0.0 },
            subtitle_display: super::hud::SubtitleDisplay { text: String::new(), timer: 0.0, duration: 0.0, is_visible: false },
            mission_mode_display: super::hud::MissionModeDisplay { mission_name: String::new(), target: String::new(), restrictions: Vec::new(), is_active: false },
            yandere_vision_indicator: false,
            is_visible: true,
        }
    }

    pub fn update(&mut self, dt: f32, yandere: &crate::yandere_script::YandereScript) {
        self.sanity_meter.current = yandere.sanity;
        self.sanity_meter.is_critical = yandere.sanity <= 33.33;
        if self.sanity_meter.is_critical {
            self.sanity_meter.heartbeat_timer += dt;
            self.sanity_meter.blur_intensity = (33.33 - yandere.sanity) / 33.33;
        } else {
            self.sanity_meter.blur_intensity = 0.0;
        }

        self.bloodiness_meter.current = yandere.bloodiness;
        self.bloodiness_meter.is_bloody = yandere.bloody_uniform;
        self.bloodiness_meter.screen_intensity = yandere.bloodiness / 100.0;

        self.reputation_meter.value = yandere.reputation.value();
        self.reputation_meter.standing = match yandere.reputation.value() {
            v if v > 33.33 => super::hud::ReputationStanding::High,
            v if v < -33.33 => super::hud::ReputationStanding::Low,
            _ => super::hud::ReputationStanding::Neutral,
        };

        self.money_display.amount = yandere.money;

        if self.subtitle_display.is_visible {
            self.subtitle_display.timer += dt;
            if self.subtitle_display.timer >= self.subtitle_display.duration {
                self.subtitle_display.is_visible = false;
            }
        }
    }

    pub fn show_subtitle(&mut self, text: String, duration: f32) {
        self.subtitle_display.text = text;
        self.subtitle_display.duration = duration;
        self.subtitle_display.timer = 0.0;
        self.subtitle_display.is_visible = true;
    }

    pub fn add_prompt(&mut self, key: String, action: String, context: String) {
        self.prompt_bar.prompts.push(super::hud::PromptEntry { key, action, context });
        self.prompt_bar.fade_timer = 3.0;
    }
}
impl Default for HUD {
    fn default() -> Self {
        Self::new()
    }
}
