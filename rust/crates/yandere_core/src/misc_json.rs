//! Port of `MiscJson.cs` (custom-mode `Misc.json`).
//!
//! Unlike the other JSON data classes, the original reads and writes this one
//! with `JsonConvert.(De)SerializeObject<MiscJson>`: a single object whose
//! keys are the C# field names.  Newtonsoft leaves missing array fields as
//! `null`, so arrays are `Option<Vec<_>>`; missing scalars keep `default`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::json_data::{self, JsonDataError};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct MiscJson {
    pub player_eyewear: i32,
    pub female_uniform: i32,
    pub male_uniform: i32,
    pub custom_female_uniform: bool,
    pub custom_male_uniform: bool,
    pub skin_color: Option<Vec<i32>>,
    pub anim_set: Option<Vec<i32>>,
    pub eye_wear: Option<Vec<i32>>,
    pub misc: Option<Vec<bool>>,
    pub hangout_pos_x: Option<Vec<f32>>,
    pub hangout_pos_y: Option<Vec<f32>>,
    pub hangout_pos_z: Option<Vec<f32>>,
    pub hangout_rot_x: Option<Vec<f32>>,
    pub hangout_rot_y: Option<Vec<f32>>,
    pub hangout_rot_z: Option<Vec<f32>>,
    #[serde(rename = "Patrol1PosX")]
    pub patrol1_pos_x: Option<Vec<f32>>,
    #[serde(rename = "Patrol1PosY")]
    pub patrol1_pos_y: Option<Vec<f32>>,
    #[serde(rename = "Patrol1PosZ")]
    pub patrol1_pos_z: Option<Vec<f32>>,
    #[serde(rename = "Patrol1RotX")]
    pub patrol1_rot_x: Option<Vec<f32>>,
    #[serde(rename = "Patrol1RotY")]
    pub patrol1_rot_y: Option<Vec<f32>>,
    #[serde(rename = "Patrol1RotZ")]
    pub patrol1_rot_z: Option<Vec<f32>>,
    #[serde(rename = "Patrol2PosX")]
    pub patrol2_pos_x: Option<Vec<f32>>,
    #[serde(rename = "Patrol2PosY")]
    pub patrol2_pos_y: Option<Vec<f32>>,
    #[serde(rename = "Patrol2PosZ")]
    pub patrol2_pos_z: Option<Vec<f32>>,
    #[serde(rename = "Patrol2RotX")]
    pub patrol2_rot_x: Option<Vec<f32>>,
    #[serde(rename = "Patrol2RotY")]
    pub patrol2_rot_y: Option<Vec<f32>>,
    #[serde(rename = "Patrol2RotZ")]
    pub patrol2_rot_z: Option<Vec<f32>>,
    #[serde(rename = "Week1EventLocation")]
    pub week1_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week2EventLocation")]
    pub week2_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week3EventLocation")]
    pub week3_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week4EventLocation")]
    pub week4_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week5EventLocation")]
    pub week5_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week6EventLocation")]
    pub week6_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week7EventLocation")]
    pub week7_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week8EventLocation")]
    pub week8_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week9EventLocation")]
    pub week9_event_location: Option<Vec<i32>>,
    #[serde(rename = "Week10EventLocation")]
    pub week10_event_location: Option<Vec<i32>>,
    pub canon_eliminations: Option<Vec<i32>>,
    pub club_accessories: Option<Vec<i32>>,
    pub strong_reactions: Option<Vec<i32>>,
    pub portrait_poses: Option<Vec<i32>>,
    pub student_tasks: Option<Vec<i32>>,
    pub invert_hairs: Option<Vec<i32>>,
    pub rival_tasks: Option<Vec<i32>>,
    pub likes: Option<Vec<f32>>,
    pub respects: Option<Vec<f32>>,
    pub fears: Option<Vec<f32>>,
}

impl MiscJson {
    /// `Path.Combine(FolderPath, "Misc.json")`.
    pub fn file_path() -> PathBuf {
        json_data::folder_path().join("Misc.json")
    }

    /// `JsonConvert.DeserializeObject<MiscJson>(File.ReadAllText(path))`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, JsonDataError> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }

    /// `File.WriteAllText(path, JsonConvert.SerializeObject(misc))`
    /// (as done by `CustomModeScript`).
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), JsonDataError> {
        std::fs::write(path, serde_json::to_string(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Misc.json")
    }

    #[test]
    fn loads_real_misc_json() {
        let misc = MiscJson::load(data_path()).expect("Misc.json");
        assert_eq!(misc.female_uniform, 1);
        assert_eq!(misc.skin_color.as_ref().map(Vec::len), Some(101));
        assert_eq!(misc.patrol2_rot_z.as_ref().map(Vec::len), Some(101));
        assert_eq!(misc.week10_event_location.as_ref().map(Vec::len), Some(11));
        assert_eq!(misc.misc.as_ref().map(Vec::len), Some(6));
        assert_eq!(misc.rival_tasks.as_deref(), Some(&[][..]));
    }

    #[test]
    fn round_trips_with_original_key_names() {
        let misc = MiscJson::load(data_path()).expect("Misc.json");
        let text = serde_json::to_string(&misc).unwrap();
        assert!(text.contains("\"Week1EventLocation\""));
        assert!(text.contains("\"HangoutRotX\""));
        let again: MiscJson = serde_json::from_str(&text).unwrap();
        assert_eq!(misc, again);
    }

    #[test]
    fn missing_arrays_are_null() {
        let misc: MiscJson = serde_json::from_str("{\"MaleUniform\":3}").unwrap();
        assert_eq!(misc.male_uniform, 3);
        assert!(misc.skin_color.is_none());
    }
}
