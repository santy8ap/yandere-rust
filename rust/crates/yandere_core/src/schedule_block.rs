//! Port of `ScheduleBlock.cs`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScheduleBlock {
    pub time: f32,
    pub destination: String,
    pub action: String,
}

impl ScheduleBlock {
    pub fn new(time: f32, destination: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            time,
            destination: destination.into(),
            action: action.into(),
        }
    }
}
