//! Port of `KeysHelper.cs`.
//!
//! Indexed globals keep a `Keys` string containing a `|`-separated list of
//! ids, so the game can enumerate every entry it has written.  The key list is
//! stored next to the values (for example `..._StudentDead_Keys`).

use crate::enums::EnumInt;
use crate::prefs;

pub const KEY_LIST_PREFIX: &str = "Keys";
pub const KEY_LIST_SEPARATOR: char = '|';
pub const PAIR_SEPARATOR: char = '^';

pub fn get_key_list_key(key: &str) -> String {
    format!("{key}{KEY_LIST_PREFIX}")
}

fn get_key_list(key_list_key: &str) -> String {
    prefs::get_string(key_list_key)
}

fn split_list(key_list: &str) -> Vec<String> {
    if key_list.is_empty() {
        Vec::new()
    } else {
        key_list.split(KEY_LIST_SEPARATOR).map(str::to_owned).collect()
    }
}

fn append_key(key_list_key: &str, key_list: &str, key: &str) {
    let value = if key_list.is_empty() {
        format!("{key_list}{key}")
    } else {
        format!("{key_list}{KEY_LIST_SEPARATOR}{key}")
    };
    prefs::set_string(key_list_key, value);
}

pub fn add_if_missing(key: &str, id: &str) {
    let key_list_key = get_key_list_key(key);
    let key_list = get_key_list(&key_list_key);
    if !split_list(&key_list).iter().any(|entry| entry == id) {
        append_key(&key_list_key, &key_list, id);
    }
}

pub fn delete(key: &str) {
    prefs::delete_key(&get_key_list_key(key));
}

pub fn get_integer_keys(key: &str) -> Vec<i32> {
    split_list(&get_key_list(&get_key_list_key(key)))
        .into_iter()
        .filter_map(|entry| entry.parse::<i32>().ok())
        .collect()
}

pub fn get_string_keys(key: &str) -> Vec<String> {
    split_list(&get_key_list(&get_key_list_key(key)))
}

pub fn get_enum_keys<T: EnumInt>(key: &str) -> Vec<T> {
    split_list(&get_key_list(&get_key_list_key(key)))
        .into_iter()
        .filter_map(|entry| entry.parse::<i32>().ok())
        .filter_map(T::from_i32)
        .collect()
}

/// Parses entries written as `<first>^<second>`.
pub fn get_keys_i32_i32(key: &str) -> Vec<(i32, i32)> {
    split_list(&get_key_list(&get_key_list_key(key)))
        .into_iter()
        .filter_map(|entry| {
            let mut parts = entry.split(PAIR_SEPARATOR);
            let first = parts.next()?.parse::<i32>().ok()?;
            let second = parts.next()?.parse::<i32>().ok()?;
            Some((first, second))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::ClubType;

    #[test]
    fn adds_ids_once_and_preserves_order() {
        prefs::reset();
        add_if_missing("Profile_1_Test_", "4");
        add_if_missing("Profile_1_Test_", "9");
        add_if_missing("Profile_1_Test_", "4");
        assert_eq!(get_integer_keys("Profile_1_Test_"), vec![4, 9]);
        assert_eq!(
            prefs::get_string("Profile_1_Test_Keys"),
            "4|9"
        );
    }

    #[test]
    fn enum_keys_use_numeric_strings_like_the_original() {
        prefs::reset();
        add_if_missing("ClubClosed_", "1");
        add_if_missing("ClubClosed_", "15");
        assert_eq!(
            get_enum_keys::<ClubType>("ClubClosed_"),
            vec![ClubType::Cooking, ClubType::Newspaper]
        );
    }

    #[test]
    fn deletes_key_list() {
        prefs::reset();
        add_if_missing("X_", "1");
        delete("X_");
        assert!(!prefs::has_key("X_Keys"));
    }
}
