//! Port of `GlobalsHelper.cs` and the collection helpers used by globals.

use crate::math::{Color, Vector2, Vector3, Vector4};
use crate::prefs;

pub fn get_bool(key: &str) -> bool {
    prefs::get_int(key) == 1
}

pub fn set_bool(key: &str, value: bool) {
    prefs::set_int(key, if value { 1 } else { 0 });
}

pub fn get_enum_int(key: &str) -> i32 {
    prefs::get_int(key)
}

pub fn set_enum_int(key: &str, value: i32) {
    prefs::set_int(key, value);
}

pub fn get_vector2(key: &str) -> Vector2 {
    Vector2::new(
        prefs::get_float(&format!("{key}_X")),
        prefs::get_float(&format!("{key}_Y")),
    )
}

pub fn set_vector2(key: &str, value: Vector2) {
    prefs::set_float(&format!("{key}_X"), value.x);
    prefs::set_float(&format!("{key}_Y"), value.y);
}

pub fn delete_vector2(key: &str) {
    prefs::delete_key(&format!("{key}_X"));
    prefs::delete_key(&format!("{key}_Y"));
}

pub fn delete_vector2_collection(key: &str, used_keys: &[i32]) {
    for id in used_keys {
        delete_vector2(&format!("{key}{id}"));
    }
    crate::keys_helper::delete(key);
}

pub fn get_vector3(key: &str) -> Vector3 {
    Vector3::new(
        prefs::get_float(&format!("{key}_X")),
        prefs::get_float(&format!("{key}_Y")),
        prefs::get_float(&format!("{key}_Z")),
    )
}

pub fn set_vector3(key: &str, value: Vector3) {
    prefs::set_float(&format!("{key}_X"), value.x);
    prefs::set_float(&format!("{key}_Y"), value.y);
    prefs::set_float(&format!("{key}_Z"), value.z);
}

pub fn delete_vector3(key: &str) {
    prefs::delete_key(&format!("{key}_X"));
    prefs::delete_key(&format!("{key}_Y"));
    prefs::delete_key(&format!("{key}_Z"));
}

pub fn delete_vector3_collection(key: &str, used_keys: &[i32]) {
    for id in used_keys {
        delete_vector3(&format!("{key}{id}"));
    }
    crate::keys_helper::delete(key);
}

/// Faithful port of the original (odd) component order: W, X, Y, Z.
pub fn get_vector4(key: &str) -> Vector4 {
    Vector4::new(
        prefs::get_float(&format!("{key}_W")),
        prefs::get_float(&format!("{key}_X")),
        prefs::get_float(&format!("{key}_Y")),
        prefs::get_float(&format!("{key}_Z")),
    )
}

pub fn set_vector4(key: &str, value: Vector4) {
    prefs::set_float(&format!("{key}_W"), value.w);
    prefs::set_float(&format!("{key}_X"), value.x);
    prefs::set_float(&format!("{key}_Y"), value.y);
    prefs::set_float(&format!("{key}_Z"), value.z);
}

pub fn delete_vector4(key: &str) {
    prefs::delete_key(&format!("{key}_W"));
    prefs::delete_key(&format!("{key}_X"));
    prefs::delete_key(&format!("{key}_Y"));
    prefs::delete_key(&format!("{key}_Z"));
}

pub fn get_color(key: &str) -> Color {
    Color::new(
        prefs::get_float(&format!("{key}_R")),
        prefs::get_float(&format!("{key}_G")),
        prefs::get_float(&format!("{key}_B")),
        prefs::get_float(&format!("{key}_A")),
    )
}

pub fn set_color(key: &str, value: Color) {
    prefs::set_float(&format!("{key}_R"), value.r);
    prefs::set_float(&format!("{key}_G"), value.g);
    prefs::set_float(&format!("{key}_B"), value.b);
    prefs::set_float(&format!("{key}_A"), value.a);
}

pub fn delete_color(key: &str) {
    prefs::delete_key(&format!("{key}_R"));
    prefs::delete_key(&format!("{key}_G"));
    prefs::delete_key(&format!("{key}_B"));
    prefs::delete_key(&format!("{key}_A"));
}

pub fn delete_color_collection(key: &str, used_keys: &[i32]) {
    for id in used_keys {
        delete_color(&format!("{key}{id}"));
    }
    crate::keys_helper::delete(key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_is_stored_as_int() {
        prefs::reset();
        set_bool("flag", true);
        assert_eq!(prefs::get_int("flag"), 1);
        assert!(get_bool("flag"));
        set_bool("flag", false);
        assert!(!get_bool("flag"));
    }

    #[test]
    fn vectors_round_trip() {
        prefs::reset();
        let v = Vector3::new(1.0, 2.0, 3.0);
        set_vector3("pos", v);
        assert_eq!(get_vector3("pos"), v);
        delete_vector3("pos");
        assert_eq!(get_vector3("pos"), Vector3::ZERO);
    }
}
