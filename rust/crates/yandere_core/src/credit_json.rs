//! Port of `CreditJson.cs`.

use std::path::PathBuf;

use crate::json_data::{self, JsonDataError};
use crate::tf_utils;

#[derive(Clone, Debug, Default)]
pub struct CreditJson {
    name: String,
    size: i32,
}

impl CreditJson {
    pub fn file_path() -> PathBuf {
        json_data::folder_path().join("Credits.json")
    }

    pub fn load_from_json(path: impl Into<PathBuf>) -> Result<Vec<CreditJson>, JsonDataError> {
        let mut credits = Vec::new();
        for entry in json_data::deserialize(path.into())? {
            credits.push(CreditJson {
                name: tf_utils::load_string(&entry, "Name"),
                size: tf_utils::load_int(&entry, "Size"),
            });
        }
        Ok(credits)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size(&self) -> i32 {
        self.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Credits.json")
    }

    #[test]
    fn loads_real_credits_json() {
        let credits = CreditJson::load_from_json(data_path()).expect("Credits.json");
        assert_eq!(credits.len(), 313);
        assert_eq!(credits[0].name(), "Ayano Aishi");
        assert_eq!(credits[0].size(), 1);
    }
}
