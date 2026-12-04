//! HUD - Main heads-up display

use serde::{Deserialize, Serialize};
use crate::enums::ClubType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReputationStanding {
    High, Neutral, Low,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SanityMeter {
    pub current: f32,
    pub max: f32,
    pub critical_threshold: f32,
    pub is_critical: bool,
    pub heartbeat_timer: f32,
    pub blur_intensity: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HealthMeter {
    pub current: f32,
    pub max: f32,
    pub is_low: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BloodinessMeter {
    pub current: f32,
    pub max: f32,
    pub is_bloody: bool,
    pub screen_intensity: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReputationMeter {
    pub value: f32,
    pub standing: ReputationStanding,
    pub pending: f32,
    pub marker_target: (f32, f32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MoneyDisplay {
    pub amount: f32,
    pub show_animation: bool,
    pub animation_timer: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClockDisplay {
    pub hour: i32,
    pub minute: i32,
    pub period: String,
    pub day_name: String,
    pub week: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClubDisplay {
    pub club: ClubType,
    pub is_leader: bool,
    pub benefit: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromptBar {
    pub prompts: Vec<PromptEntry>,
    pub fade_timer: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromptEntry {
    pub key: String,
    pub action: String,
    pub context: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubtitleDisplay {
    pub text: String,
    pub timer: f32,
    pub duration: f32,
    pub is_visible: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MissionModeDisplay {
    pub mission_name: String,
    pub target: String,
    pub restrictions: Vec<String>,
    pub is_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectiveDisplay {
    pub current_objective: String,
    pub progress: f32,
    pub is_active: bool,
}