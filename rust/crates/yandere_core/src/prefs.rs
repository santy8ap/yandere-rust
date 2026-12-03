//! A faithful, thread-local replacement for Unity's `PlayerPrefs`.
//!
//! The original game stores every persistent value through `PlayerPrefs`.
//! Keeping the same string keys is important both for save compatibility and
//! for keeping the ported C# logic easy to compare with the decompiled source.
//!
//! Unity's API is process-global and typed only at the call site.  We mirror
//! that with a thread-local store so ported static helpers can keep their
//! original signatures (`GameGlobals::profile()` etc.) without threading a
//! save object through every function.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PrefValue {
    Int(i64),
    Float(f32),
    Text(String),
}

impl PrefValue {
    pub fn as_int(&self) -> i32 {
        match self {
            Self::Int(v) => *v as i32,
            Self::Float(v) => *v as i32,
            Self::Text(v) => v.parse::<i32>().unwrap_or(0),
        }
    }

    pub fn as_float(&self) -> f32 {
        match self {
            Self::Int(v) => *v as f32,
            Self::Float(v) => *v,
            Self::Text(v) => v.parse::<f32>().unwrap_or(0.0),
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            Self::Int(v) => v.to_string(),
            Self::Float(v) => v.to_string(),
            Self::Text(v) => v.clone(),
        }
    }
}

/// Backing store abstraction.  Production uses [`FilePrefs`]; tests use
/// [`MemoryPrefs`] so they never touch the user's save files.
pub trait PrefsStore {
    fn get(&self, key: &str) -> Option<PrefValue>;
    fn set(&mut self, key: String, value: PrefValue);
    fn has_key(&self, key: &str) -> bool;
    fn delete_key(&mut self, key: &str);
    fn delete_all(&mut self);
    fn save(&mut self) -> io::Result<()>;
    fn snapshot(&self) -> BTreeMap<String, PrefValue>;
}

#[derive(Default, Clone, Debug)]
pub struct MemoryPrefs {
    values: BTreeMap<String, PrefValue>,
}

impl MemoryPrefs {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_values(values: BTreeMap<String, PrefValue>) -> Self {
        Self { values }
    }

    pub fn values(&self) -> &BTreeMap<String, PrefValue> {
        &self.values
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

impl PrefsStore for MemoryPrefs {
    fn get(&self, key: &str) -> Option<PrefValue> {
        self.values.get(key).cloned()
    }

    fn set(&mut self, key: String, value: PrefValue) {
        self.values.insert(key, value);
    }

    fn has_key(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    fn delete_key(&mut self, key: &str) {
        self.values.remove(key);
    }

    fn delete_all(&mut self) {
        self.values.clear();
    }

    fn save(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn snapshot(&self) -> BTreeMap<String, PrefValue> {
        self.values.clone()
    }
}

/// Simple JSON-backed store used by the native build.
///
/// It intentionally stores the *same keys* as Unity's `PlayerPrefs`, so a save
/// file can be inspected and migrated with the original key names.
#[derive(Debug)]
pub struct FilePrefs {
    path: PathBuf,
    values: BTreeMap<String, PrefValue>,
}

impl FilePrefs {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let values = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?,
            Err(err) if err.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(err) => return Err(err),
        };
        Ok(Self { path, values })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl PrefsStore for FilePrefs {
    fn get(&self, key: &str) -> Option<PrefValue> {
        self.values.get(key).cloned()
    }

    fn set(&mut self, key: String, value: PrefValue) {
        self.values.insert(key, value);
    }

    fn has_key(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    fn delete_key(&mut self, key: &str) {
        self.values.remove(key);
    }

    fn delete_all(&mut self) {
        self.values.clear();
    }

    fn save(&mut self) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let text = serde_json::to_string_pretty(&self.values)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        fs::write(&self.path, text)
    }

    fn snapshot(&self) -> BTreeMap<String, PrefValue> {
        self.values.clone()
    }
}

thread_local! {
    static STORE: RefCell<Box<dyn PrefsStore>> =
        RefCell::new(Box::new(MemoryPrefs::new()));
}

fn with_store<R>(f: impl FnOnce(&mut Box<dyn PrefsStore>) -> R) -> R {
    STORE.with(|store| f(&mut store.borrow_mut()))
}

/// Replace the current store.  The old store is dropped without saving.
pub fn install(store: Box<dyn PrefsStore>) {
    STORE.with(|slot| *slot.borrow_mut() = store);
}

/// Install a fresh empty in-memory store.  Intended for tests.
pub fn reset() {
    install(Box::new(MemoryPrefs::new()));
}

pub fn snapshot() -> BTreeMap<String, PrefValue> {
    with_store(|store| store.snapshot())
}

pub fn load_values(values: BTreeMap<String, PrefValue>) {
    install(Box::new(MemoryPrefs::from_values(values)));
}

pub fn keys() -> Vec<String> {
    with_store(|store| store.snapshot().into_keys().collect())
}

// ---------------------------------------------------------------------------
// PlayerPrefs-compatible accessors
// ---------------------------------------------------------------------------

pub fn get_int(key: &str) -> i32 {
    with_store(|store| store.get(key).map(|v| v.as_int()).unwrap_or(0))
}

pub fn set_int(key: &str, value: i32) {
    with_store(|store| store.set(key.to_owned(), PrefValue::Int(value as i64)));
}

pub fn get_float(key: &str) -> f32 {
    with_store(|store| store.get(key).map(|v| v.as_float()).unwrap_or(0.0))
}

pub fn set_float(key: &str, value: f32) {
    with_store(|store| store.set(key.to_owned(), PrefValue::Float(value)));
}

pub fn get_string(key: &str) -> String {
    with_store(|store| {
        store
            .get(key)
            .map(|v| v.as_string())
            .unwrap_or_default()
    })
}

pub fn set_string(key: &str, value: impl Into<String>) {
    with_store(|store| store.set(key.to_owned(), PrefValue::Text(value.into())));
}

pub fn has_key(key: &str) -> bool {
    with_store(|store| store.has_key(key))
}

pub fn delete_key(key: &str) {
    with_store(|store| store.delete_key(key));
}

pub fn delete_all() {
    with_store(|store| store.delete_all());
}

pub fn save() {
    let _ = with_store(|store| store.save());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_unity() {
        reset();
        assert_eq!(get_int("missing"), 0);
        assert_eq!(get_float("missing"), 0.0);
        assert_eq!(get_string("missing"), "");
        assert!(!has_key("missing"));
    }

    #[test]
    fn stores_each_pref_type() {
        reset();
        set_int("i", 7);
        set_float("f", 2.5);
        set_string("s", "hello");
        assert_eq!(get_int("i"), 7);
        assert_eq!(get_float("f"), 2.5);
        assert_eq!(get_string("s"), "hello");
        assert!(has_key("i"));
        delete_key("i");
        assert!(!has_key("i"));
    }

    #[test]
    fn typed_getters_convert_like_player_prefs() {
        reset();
        set_int("i", 4);
        assert_eq!(get_float("i"), 4.0);
        set_float("f", 3.9);
        assert_eq!(get_int("f"), 3);
        set_string("s", "12");
        assert_eq!(get_int("s"), 12);
    }
}
