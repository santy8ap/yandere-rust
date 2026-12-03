//! Port of `JsonData.cs` (JsonFx replaced by `serde_json`).
//!
//! The original resolves `Application.streamingAssetsPath/JSON`.  The native
//! port has no Unity player, so the folder is configurable and defaults to
//! `assets/JSON` relative to the current working directory.  The environment
//! variable `YANDERE_JSON_PATH` overrides it, which is convenient for tests
//! and for running the game against the original StreamingAssets folder.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde_json::{Map, Value};

static FOLDER_PATH: RwLock<Option<PathBuf>> = RwLock::new(None);

#[derive(Debug)]
pub enum JsonDataError {
    Io(io::Error),
    Parse(serde_json::Error),
    Invalid(String),
}

impl fmt::Display for JsonDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Parse(err) => write!(f, "JSON error: {err}"),
            Self::Invalid(message) => write!(f, "invalid JSON data: {message}"),
        }
    }
}

impl std::error::Error for JsonDataError {}

impl From<io::Error> for JsonDataError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for JsonDataError {
    fn from(value: serde_json::Error) -> Self {
        Self::Parse(value)
    }
}

pub fn set_folder_path(path: impl Into<PathBuf>) {
    *FOLDER_PATH.write().expect("JSON folder lock") = Some(path.into());
}

pub fn folder_path() -> PathBuf {
    if let Some(path) = FOLDER_PATH.read().expect("JSON folder lock").clone() {
        return path;
    }
    if let Ok(path) = std::env::var("YANDERE_JSON_PATH") {
        return PathBuf::from(path);
    }
    let relative = PathBuf::from("assets").join("JSON");
    if relative.is_dir() {
        return relative;
    }
    // Not launched from the workspace root: look next to the executable and
    // in its ancestors (`target/debug/yandere_game` -> workspace `assets`).
    if let Ok(exe) = std::env::current_exe() {
        if let Some(found) = exe
            .ancestors()
            .skip(1)
            .map(|dir| dir.join(&relative))
            .find(|candidate| candidate.is_dir())
        {
            return found;
        }
    }
    relative
}

/// Equivalent of `JsonData.Deserialize`: read an array of JSON objects.
pub fn deserialize(filename: impl AsRef<Path>) -> Result<Vec<Map<String, Value>>, JsonDataError> {
    let text = std::fs::read_to_string(filename)?;
    let value: Value = serde_json::from_str(&text)?;
    let array = value
        .as_array()
        .ok_or_else(|| JsonDataError::Invalid("expected a JSON array".to_owned()))?;
    let mut result = Vec::with_capacity(array.len());
    for entry in array {
        let object = entry
            .as_object()
            .ok_or_else(|| JsonDataError::Invalid("expected an array of objects".to_owned()))?;
        result.push(object.clone());
    }
    Ok(result)
}
