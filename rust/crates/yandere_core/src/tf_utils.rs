//! Port of the data-access half of `TFUtils.cs` (Assembly-CSharp-firstpass).
//!
//! The original is a general Unity utility class.  This port covers the JSON
//! helpers used by the game data loaders; Unity-only helpers (GameObject
//! hierarchy search, debug views, etc.) belong to the rendering layer and are
//! not part of the core.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

pub const EPOCH_SECONDS: i64 = 0;

pub fn assert_key_exists(dict: &Map<String, Value>, key: &str) {
    assert!(
        dict.contains_key(key),
        "Could not find the key '{key}' in the given dictionary"
    );
}

fn value<'a>(dict: &'a Map<String, Value>, key: &str) -> &'a Value {
    assert_key_exists(dict, key);
    &dict[key]
}

/// `Convert.ToInt32(object)`-compatible conversion for the JSON value types
/// produced by JsonFx.
pub fn load_int(dict: &Map<String, Value>, key: &str) -> i32 {
    let value = value(dict, key);
    match value {
        Value::String(text) => text
            .trim()
            .parse::<i32>()
            .unwrap_or_else(|_| panic!("Could not convert key({key}) value({text}) to Int32")),
        Value::Number(number) => number
            .as_i64()
            .map(|v| v as i32)
            .or_else(|| number.as_f64().map(|v| v as i32))
            .unwrap_or(0),
        Value::Bool(flag) => i32::from(*flag),
        Value::Null => 0,
        other => panic!("Could not convert key({key}) value({other}) to Int32"),
    }
}

pub fn try_load_int(dict: &Map<String, Value>, key: &str) -> Option<i32> {
    dict.contains_key(key).then(|| load_int(dict, key))
}

pub fn load_bool_as_int(dict: &Map<String, Value>, key: &str) -> bool {
    load_int(dict, key) != 0
}

/// Faithful `LoadFloat`: the original casts the value to string and parses it
/// with `NumberStyles.Float` + invariant culture.  Numeric JSON values are
/// accepted too so the helper is less brittle outside the original data set.
pub fn load_float(dict: &Map<String, Value>, key: &str) -> f32 {
    let value = value(dict, key);
    match value {
        Value::String(text) => text.trim().parse::<f32>().unwrap_or(0.0),
        Value::Number(number) => number.as_f64().unwrap_or(0.0) as f32,
        Value::Bool(flag) => {
            if *flag { 1.0 } else { 0.0 }
        }
        Value::Null => 0.0,
        other => panic!("Could not convert key({key}) value({other}) to float"),
    }
}

pub fn try_load_float(dict: &Map<String, Value>, key: &str) -> Option<f32> {
    dict.contains_key(key).then(|| load_float(dict, key))
}

pub fn load_string(dict: &Map<String, Value>, key: &str) -> String {
    match value(dict, key) {
        Value::String(text) => text.clone(),
        other => panic!("Could not cast key({key}) value({other}) to String"),
    }
}

pub fn try_load_string(dict: &Map<String, Value>, key: &str) -> Option<String> {
    dict.contains_key(key).then(|| load_string(dict, key))
}

pub fn load_dict(dict: &Map<String, Value>, key: &str) -> Map<String, Value> {
    match value(dict, key) {
        Value::Object(object) => object.clone(),
        other => panic!("Could not cast key({key}) value({other}) to Dictionary"),
    }
}

pub fn try_load_dict(dict: &Map<String, Value>, key: &str) -> Option<Map<String, Value>> {
    dict.contains_key(key).then(|| load_dict(dict, key))
}

pub fn load_list(dict: &Map<String, Value>, key: &str) -> Vec<Value> {
    match value(dict, key) {
        Value::Array(array) => array.clone(),
        other => panic!("Could not cast key({key}) value({other}) to List"),
    }
}

/// Port of `TFUtils.DurationToString`.
pub fn duration_to_string(mut duration: i32) -> String {
    if duration < 60 {
        return format!("{duration}s");
    }
    let seconds = duration % 60;
    duration -= seconds;
    let mut minutes = duration / 60;
    if minutes < 60 {
        if seconds == 0 {
            return format!("{minutes}m");
        }
        return format!("{minutes}m {seconds}s");
    }
    let mut hours = minutes / 60;
    minutes %= 60;
    if hours < 24 {
        if minutes == 0 {
            return format!("{hours}h");
        }
        return format!("{hours}h {minutes}m");
    }
    let days = hours / 24;
    hours %= 24;
    if hours == 0 {
        return format!("{days}d");
    }
    format!("{days}d {hours}h")
}

pub fn epoch_time() -> i32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i32)
        .unwrap_or(0)
}

pub fn epoch_to_seconds(seconds: i32) -> i64 {
    EPOCH_SECONDS + seconds as i64
}

pub fn bool_to_int(value: bool) -> i32 {
    i32::from(value)
}

/// A small helper used by tests and debug output.
pub fn debug_dict_to_string(dict: &Map<String, Value>) -> String {
    let mut sorted = BTreeMap::new();
    for (key, value) in dict {
        sorted.insert(key.clone(), value.clone());
    }
    serde_json::to_string_pretty(&sorted).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn object() -> Map<String, Value> {
        json!({
            "ID": "7",
            "Float": "1.5",
            "Name": "Osana",
            "Flag": "0",
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn parses_the_original_string_encoded_numbers() {
        let data = object();
        assert_eq!(load_int(&data, "ID"), 7);
        assert_eq!(load_float(&data, "Float"), 1.5);
        assert_eq!(load_string(&data, "Name"), "Osana");
        assert!(!load_bool_as_int(&data, "Flag"));
    }

    #[test]
    fn missing_key_panics_like_assert_key_exists() {
        let data = object();
        let result = std::panic::catch_unwind(|| load_int(&data, "Missing"));
        assert!(result.is_err());
    }

    #[test]
    fn duration_formatting_matches_original() {
        assert_eq!(duration_to_string(45), "45s");
        assert_eq!(duration_to_string(60), "1m");
        assert_eq!(duration_to_string(125), "2m 5s");
        assert_eq!(duration_to_string(3 * 3600 + 7 * 60), "3h 7m");
        assert_eq!(duration_to_string(2 * 86400 + 5 * 3600), "2d 5h");
    }
}
