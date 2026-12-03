//! Data side of pose mode: `StudentCosmeticSheet.cs`, `BoneData.cs`,
//! `SerializedPose.cs` and the file format / path of `PoseSerializer.cs`.
//!
//! `PoseSerializer` writes `JsonUtility.ToJson(SerializedPose)` where
//! `CosmeticData` is itself the `JsonUtility` JSON of a
//! `StudentCosmeticSheet` (a JSON string nested in JSON).  `JsonUtility` uses
//! the C# field names and leaves missing fields at `default(T)`, which is
//! all-zero for `Color`, `Quaternion` and numbers.  Applying the pose to a
//! skeleton (`CosmeticScript`, `Transform`) belongs to the engine layer.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::json_data::JsonDataError;
use crate::math::{Color, Quaternion, Vector3};

/// `PoseSerializer.SavePath` = `"{0}/Poses/{1}"`.
pub const SAVE_PATH: &str = "{0}/Poses/{1}";

fn zero_color() -> Color {
    Color::CLEAR
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct StudentCosmeticSheet {
    pub gender: i32,
    pub hairstyle: i32,
    pub accessory: i32,
    pub breast_size: f32,
    pub stockings: String,
    #[serde(default = "zero_color")]
    pub hair_color: Color,
    #[serde(default = "zero_color")]
    pub eye_color: Color,
    pub blendshapes: Vec<f32>,
    pub male: bool,
    pub teacher: bool,
    pub custom_hair: bool,
    pub bloody: bool,
    pub schoolwear: i32,
}

impl Default for StudentCosmeticSheet {
    fn default() -> Self {
        Self {
            gender: 0,
            hairstyle: 0,
            accessory: 0,
            breast_size: 0.0,
            stockings: String::new(),
            hair_color: Color::CLEAR,
            eye_color: Color::CLEAR,
            blendshapes: Vec::new(),
            male: false,
            teacher: false,
            custom_hair: false,
            bloody: false,
            schoolwear: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BoneData {
    pub bone_name: String,
    pub local_rotation: Quaternion,
    pub local_position: Vector3,
    pub local_scale: Vector3,
}

/// Name `PoseSerializer.getBoneData` stores for the root transform.
pub const ROOT_BONE_NAME: &str = "StudentRoot";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct SerializedPose {
    pub cosmetic_data: String,
    pub bone_data: Vec<BoneData>,
}

impl SerializedPose {
    pub fn new(sheet: &StudentCosmeticSheet, bones: Vec<BoneData>) -> Result<Self, JsonDataError> {
        Ok(Self {
            cosmetic_data: serde_json::to_string(sheet)?,
            bone_data: bones,
        })
    }

    pub fn cosmetic_sheet(&self) -> Result<StudentCosmeticSheet, JsonDataError> {
        Ok(serde_json::from_str(&self.cosmetic_data)?)
    }

    /// `string.Format(SavePath, streamingAssetsPath, poseName + ".txt")`.
    pub fn file_path(streaming_assets: impl AsRef<Path>, pose_name: &str) -> PathBuf {
        streaming_assets
            .as_ref()
            .join("Poses")
            .join(format!("{pose_name}.txt"))
    }

    /// File half of `SerializePose`: creates the folder and writes the JSON.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), JsonDataError> {
        let path = path.as_ref();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string(self)?)?;
        Ok(())
    }

    /// File half of `DeserializePose`; `Ok(None)` when the file is missing
    /// (the original silently returns).
    pub fn load(path: impl AsRef<Path>) -> Result<Option<Self>, JsonDataError> {
        let path = path.as_ref();
        if !path.exists() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_str(&std::fs::read_to_string(path)?)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_json_round_trip_with_unity_field_names() {
        let sheet = StudentCosmeticSheet {
            hairstyle: 3,
            hair_color: Color::new(1.0, 0.5, 0.25, 1.0),
            blendshapes: vec![0.0, 50.0],
            male: true,
            ..Default::default()
        };
        let pose = SerializedPose::new(
            &sheet,
            vec![BoneData {
                bone_name: ROOT_BONE_NAME.into(),
                local_rotation: Quaternion::IDENTITY,
                ..Default::default()
            }],
        )
        .unwrap();
        assert!(pose.cosmetic_data.contains("\"HairColor\":{\"r\":1.0"));
        let text = serde_json::to_string(&pose).unwrap();
        assert!(text.contains("\"BoneData\":[{\"BoneName\":\"StudentRoot\""));
        let back: SerializedPose = serde_json::from_str(&text).unwrap();
        assert_eq!(back.cosmetic_sheet().unwrap(), sheet);
    }

    #[test]
    fn missing_fields_use_unity_defaults() {
        let sheet: StudentCosmeticSheet = serde_json::from_str("{\"Hairstyle\":2}").unwrap();
        assert_eq!(sheet.hairstyle, 2);
        assert_eq!(sheet.hair_color, Color::CLEAR);
        let bone: BoneData = serde_json::from_str("{}").unwrap();
        assert_eq!(bone.local_rotation, Quaternion::default());
    }

    #[test]
    fn path_layout() {
        let path = SerializedPose::file_path("/sa", "Pose1");
        assert_eq!(path, PathBuf::from("/sa/Poses/Pose1.txt"));
    }
}
