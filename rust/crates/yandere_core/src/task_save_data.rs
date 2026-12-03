//! Engine-independent port of `TaskSaveData.cs`.
//!
//! This is the serializable snapshot of the task-related `PlayerPrefs`.
//! `WriteToGlobals` intentionally mirrors the original: it restores kitten,
//! guitar and task-status values, but not the horuda photo set.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::globals::task_globals;

/// Port of `TaskSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskSaveData {
    /// `IntHashSet` of photo IDs whose guitar photo was taken.
    pub guitar_photo: BTreeSet<i32>,
    /// `IntHashSet` of photo IDs whose kitten photo was taken.
    pub kitten_photo: BTreeSet<i32>,
    /// `IntHashSet` of photo IDs whose horuda photo was taken.
    pub horuda_photo: BTreeSet<i32>,
    /// `IntAndIntDictionary` of task ID to `TaskStatus`.
    pub task_status: BTreeMap<i32, i32>,
}

impl TaskSaveData {
    /// `TaskSaveData.ReadFromGlobals`.
    pub fn read_from_globals() -> Self {
        let mut data = Self::default();

        for photo_id in task_globals::keys_of_guitar_photo() {
            if task_globals::get_guitar_photo(photo_id) {
                data.guitar_photo.insert(photo_id);
            }
        }

        for photo_id in task_globals::keys_of_kitten_photo() {
            if task_globals::get_kitten_photo(photo_id) {
                data.kitten_photo.insert(photo_id);
            }
        }

        for photo_id in task_globals::keys_of_horuda_photo() {
            if task_globals::get_horuda_photo(photo_id) {
                data.horuda_photo.insert(photo_id);
            }
        }

        for task_id in task_globals::keys_of_task_status() {
            data.task_status
                .insert(task_id, task_globals::get_task_status(task_id));
        }

        data
    }

    /// `TaskSaveData.WriteToGlobals`.
    pub fn write_to_globals(&self) {
        for &photo_id in &self.kitten_photo {
            task_globals::set_kitten_photo(photo_id, true);
        }

        for &photo_id in &self.guitar_photo {
            task_globals::set_guitar_photo(photo_id, true);
        }

        // The original never writes `horudaPhoto` back to the globals.
        for (&task_id, &status) in &self.task_status {
            task_globals::set_task_status(task_id, status);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::game_globals;
    use crate::prefs;

    fn fresh_profile() {
        prefs::reset();
        game_globals::set_profile(1);
    }

    #[test]
    fn read_collects_only_true_photo_flags_and_every_status() {
        fresh_profile();
        task_globals::set_guitar_photo(1, true);
        task_globals::set_guitar_photo(2, false);
        task_globals::set_kitten_photo(3, true);
        task_globals::set_horuda_photo(4, true);
        task_globals::set_task_status(5, 2);
        task_globals::set_task_status(6, 0);

        let data = TaskSaveData::read_from_globals();

        assert_eq!(data.guitar_photo, BTreeSet::from([1]));
        assert_eq!(data.kitten_photo, BTreeSet::from([3]));
        assert_eq!(data.horuda_photo, BTreeSet::from([4]));
        assert_eq!(data.task_status, BTreeMap::from([(5, 2), (6, 0)]));
    }

    #[test]
    fn write_restores_kitten_guitar_and_status_values() {
        fresh_profile();
        let data = TaskSaveData {
            guitar_photo: BTreeSet::from([1, 2]),
            kitten_photo: BTreeSet::from([3]),
            horuda_photo: BTreeSet::from([4]),
            task_status: BTreeMap::from([(5, 2), (6, 3)]),
        };

        data.write_to_globals();

        assert!(task_globals::get_guitar_photo(1));
        assert!(task_globals::get_guitar_photo(2));
        assert!(task_globals::get_kitten_photo(3));
        assert_eq!(task_globals::get_task_status(5), 2);
        assert_eq!(task_globals::get_task_status(6), 3);
    }

    #[test]
    fn write_does_not_restore_horuda_photos_like_the_original() {
        fresh_profile();
        let data = TaskSaveData {
            horuda_photo: BTreeSet::from([4]),
            ..Default::default()
        };

        data.write_to_globals();

        assert!(!task_globals::get_horuda_photo(4));
        assert!(task_globals::keys_of_horuda_photo().is_empty());
    }

    #[test]
    fn a_full_round_trip_preserves_the_supported_fields() {
        fresh_profile();
        task_globals::set_guitar_photo(1, true);
        task_globals::set_kitten_photo(3, true);
        task_globals::set_task_status(5, 2);
        let data = TaskSaveData::read_from_globals();

        prefs::reset();
        game_globals::set_profile(1);
        data.write_to_globals();

        let restored = TaskSaveData::read_from_globals();
        assert_eq!(restored.guitar_photo, data.guitar_photo);
        assert_eq!(restored.kitten_photo, data.kitten_photo);
        assert_eq!(restored.task_status, data.task_status);
        assert!(restored.horuda_photo.is_empty());
    }
}
