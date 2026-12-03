//! Achievement notifications. Keep one popup for the lifetime of the application
//! so its preference snapshot and animation survive scene changes. Initialize and
//! update it on the thread that owns the active preference store.

use crate::math::{lerp, move_towards, Vector3};
use crate::prefs;

const HIDDEN_Y: f32 = -613.0;
const SHOWN_Y: f32 = -413.0;

pub struct AchievementEntry<I> {
    pub key: String,
    pub label: Option<String>,
    pub icon: Option<I>,
}

#[derive(Debug, PartialEq)]
pub struct VisibleAchievement<'a, I> {
    pub index: usize,
    pub label: &'a str,
    pub icon: Option<&'a I>,
}

pub struct AchievementPopup<I> {
    catalog: Vec<AchievementEntry<I>>,
    previous: Vec<i32>,
    visible_index: Option<usize>,
    poll_timer: f32,
    show_timer: f32,
    y: f32,
}

impl<I> AchievementPopup<I> {
    /// Slot zero is reserved. Existing preference values form the initial snapshot.
    pub fn new(catalog: Vec<AchievementEntry<I>>) -> Self {
        let mut previous = vec![0; catalog.len()];
        for (entry, value) in catalog.iter().zip(&mut previous).skip(1) {
            *value = prefs::get_int(&entry.key);
        }
        Self {
            catalog,
            previous,
            visible_index: None,
            poll_timer: 0.0,
            show_timer: 0.0,
            y: HIDDEN_Y,
        }
    }

    /// Advance one frame. Polling and display duration use scaled seconds.
    /// The slide in and out uses unscaled seconds.
    pub fn update(&mut self, delta_time: f32, unscaled_delta_time: f32) {
        if self.visible_index.is_some() {
            self.show_timer += delta_time;
            if self.show_timer < 5.0 {
                self.y = lerp(self.y, SHOWN_Y, 10.0 * unscaled_delta_time);
            } else {
                if self.y != HIDDEN_Y {
                    self.y = move_towards(self.y, HIDDEN_Y, 100.0 * unscaled_delta_time);
                }
                // Adjacent f32 values at -613 are farther apart than Unity's
                // vector equality tolerance, and X and Z never move.
                if self.y == HIDDEN_Y {
                    self.visible_index = None;
                    self.show_timer = 0.0;
                }
            }
            return;
        }

        self.poll_timer = move_towards(self.poll_timer, 1.0, delta_time);
        if self.poll_timer != 1.0 {
            return;
        }
        self.poll_timer = 0.0;
        if prefs::get_int("a") != 1 {
            return;
        }
        prefs::set_int("a", 0);

        let mut index = 1;
        while index < self.catalog.len() {
            let current = prefs::get_int(&self.catalog[index].key);
            if current != self.previous[index] {
                self.previous[index] = current;
                self.visible_index = Some(index);
                // A match resumes the original scan at 100. Entries already
                // checked above that index have their current snapshot.
                index = (index + 1).max(100);
            } else {
                index += 1;
            }
        }
    }

    pub fn visible(&self) -> Option<VisibleAchievement<'_, I>> {
        let index = self.visible_index?;
        let entry = &self.catalog[index];
        Some(VisibleAchievement {
            index,
            label: entry.label.as_deref().unwrap_or_default(),
            icon: entry.icon.as_ref(),
        })
    }

    pub fn position(&self) -> Vector3 {
        Vector3::new(637.0, self.y, 0.0)
    }

    /// Clear remembered counts when the title menu resets checklist progress.
    pub fn reset_previous(&mut self) {
        self.previous.fill(0);
    }
}
