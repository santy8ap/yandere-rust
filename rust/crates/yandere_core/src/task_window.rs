//! Engine-independent port of `TaskWindowScript.cs`.
//!
//! The task window is the prompt that appears when the player talks to a
//! student who offers a side-quest.  It decides whether the student has a
//! unique task or a generic one, accepts or refuses the task, updates the
//! related props and plays the "task complete" letter animation.  Textures,
//! portraits, audio and prompt-bar widgets are left to the Bevy layer; the
//! state machine returns every mutation as a [`TaskWindowTick`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::enums::StudentInteractionType;
use crate::globals::game_globals;

/// Students with a hand-authored task in the modern (non-1980s) mode.
pub const MODERN_UNIQUE_TASKS: [usize; 29] = [
    4, 6, 8, 11, 12, 21, 22, 23, 24, 25, 28, 30, 36, 37, 38, 41, 46, 47, 48, 49, 50, 52, 65, 76,
    77, 78, 79, 80, 81,
];

/// Students with a hand-authored task in the 1980s mode.  Everyone else gets
/// a generic task; in custom mode even these students get one.
pub fn eighties_unique_task(student_id: usize) -> bool {
    (11..=20).contains(&student_id) || student_id == 79
}

/// `TaskWindowScript.GenericCheck` / `AltGenericCheck`.
pub fn generic_task(eighties: bool, custom_mode: bool, student_id: usize) -> bool {
    if eighties {
        let special = eighties_unique_task(student_id);
        if custom_mode && special {
            true
        } else {
            !special
        }
    } else {
        !MODERN_UNIQUE_TASKS.contains(&student_id)
    }
}

/// Effects of `TaskWindowScript.TaskCheck`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskCheckTick {
    /// `Yandere.Inventory.Book = false`.
    pub book_cleared: bool,
    /// `CheckOutBook.UpdatePrompt()`.
    pub check_out_book_prompt_update: bool,
    /// `Cosmetic.TaskScarf.SetActive(true)`.
    pub task_scarf_active: bool,
    /// The original picks a random material color for the scarf.
    pub randomize_scarf_color: bool,
    /// `Cosmetic.MaleAccessories[1].SetActive(true)`.
    pub male_accessory_1_active: bool,
    /// `Cosmetic.Stockings = "ShortPink"`.
    pub stockings: Option<&'static str>,
    pub put_on_stockings: bool,
    /// `Yandere.Inventory.Money += money_delta`.
    pub money_delta: f32,
    pub update_money: bool,
}

/// Presentation and student mutations produced by the task window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskWindowTick {
    pub window_open: Option<bool>,
    pub time_scale: Option<f32>,
    /// `TaskWindowScript.StudentID`.
    pub student_id: Option<usize>,
    /// The local `ID` used for the description and icon.
    pub display_id: Option<usize>,
    pub generic: Option<bool>,
    /// `TaskManager.TaskStatus[StudentID] = 1`.
    pub accepted_student: Option<usize>,
    pub refused_student: Option<usize>,
    /// `TargetStudent.TalkTimer = 100`.
    pub talk_timer: Option<f32>,
    /// `TargetStudent.Interaction`.
    pub interaction: Option<StudentInteractionType>,
    /// `TargetStudent.TaskPhase`.
    pub task_phase: Option<i32>,
    /// `TargetStudent.TaskRejected`.
    pub task_rejected: Option<i32>,
    /// `TargetStudent.Pestered += pestered_delta`.
    pub pestered_delta: i32,
    /// `Inventory.ItemsRequested[id] += 1`.
    pub items_requested_delta: Vec<usize>,
    /// `UpdateTaskObjects` ran for this student.
    pub update_task_objects: Option<usize>,
    /// `SewingMachine.Check = true`.
    pub sewing_machine_check: bool,
    pub play_jingle: bool,
    pub activated_letters: Vec<usize>,
    /// Every `TaskCompleteLetters[i].Return()` call.
    pub returned_letters: bool,
    pub dialogue_wheel_end: bool,
    pub completed_student: Option<usize>,
    /// `Inventory.ItemsRequested[id] -= 1`.
    pub items_requested_decrements: Vec<usize>,
    /// `Inventory.ItemsCollected[id] -= 1`.
    pub items_collected_decrements: Vec<usize>,
    pub task_check: Option<TaskCheckTick>,
}

/// `TaskWindowScript.UpdateWindow` / `Update` / `TaskCheck` state machine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskWindow {
    /// `TaskWindowScript.StudentID`.
    pub student_id: usize,
    /// `TaskWindowScript.ID`, used as the completion-letter index.
    pub id: usize,
    pub generic: bool,
    pub window_open: bool,
    pub custom_mode: bool,
    pub eighties: bool,
    pub task_complete: bool,
    pub true_timer: f32,
    pub timer: f32,
    pub time_scale: f32,
    /// `TaskCompleteLetters.Length`.
    pub letters_len: usize,
    /// `TargetStudent.GenericTaskID` for the selected student.
    pub target_generic_task_id: usize,
}

impl Default for TaskWindow {
    fn default() -> Self {
        Self {
            student_id: 0,
            id: 0,
            generic: false,
            window_open: false,
            custom_mode: false,
            eighties: false,
            task_complete: false,
            true_timer: 0.0,
            timer: 0.0,
            time_scale: 1.0,
            letters_len: 13,
            target_generic_task_id: 0,
        }
    }
}

impl TaskWindow {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskWindowScript.Start`.
    pub fn start(&mut self) {
        self.eighties = game_globals::eighties();
        self.custom_mode = game_globals::custom_mode();
        self.window_open = false;
        if !self.eighties {
            // `UpdateTaskObjects(30)` checks the current `StudentID` field,
            // which is still 0 during Start, so this is normally a no-op.
            let _ = self.update_task_objects(30);
        }
    }

    /// `TaskWindowScript.GenericCheck`.
    pub fn generic_check(&mut self, student_id: usize) -> bool {
        self.generic = generic_task(self.eighties, self.custom_mode, student_id);
        self.generic
    }

    /// `TaskWindowScript.AltGenericCheck`.
    pub fn alt_generic_check(&mut self, temp_id: usize) -> bool {
        self.generic = generic_task(self.eighties, self.custom_mode, temp_id);
        self.generic
    }

    /// `TaskWindowScript.UpdateWindow`.
    pub fn update_window(
        &mut self,
        student_id: usize,
        generic_task_ids: &BTreeMap<usize, usize>,
    ) -> TaskWindowTick {
        self.student_id = student_id;
        let mut generic = self.generic_check(student_id);
        if self.custom_mode {
            generic = true;
        }

        let display_id = if generic {
            if self.eighties {
                generic_task_ids.get(&student_id).copied().unwrap_or(0)
            } else {
                0
            }
        } else {
            student_id
        };
        self.target_generic_task_id = generic_task_ids.get(&student_id).copied().unwrap_or(0);
        self.generic = false;
        self.window_open = true;
        self.time_scale = 0.0001;

        TaskWindowTick {
            window_open: Some(true),
            time_scale: Some(0.0001),
            student_id: Some(student_id),
            display_id: Some(display_id),
            generic: Some(generic),
            ..Default::default()
        }
    }

    /// The "Accept" button in `TaskWindowScript.Update`.
    pub fn accept(&mut self) -> TaskWindowTick {
        let mut tick = TaskWindowTick {
            window_open: Some(false),
            time_scale: Some(1.0),
            accepted_student: Some(self.student_id),
            talk_timer: Some(100.0),
            interaction: Some(StudentInteractionType::GivingTask),
            task_phase: Some(4),
            task_rejected: Some(0),
            ..Default::default()
        };

        if !self.eighties {
            if self.update_task_objects(self.student_id) {
                tick.update_task_objects = Some(self.student_id);
                tick.sewing_machine_check = true;
            }
        } else if !self.custom_mode {
            if !eighties_unique_task(self.student_id) {
                tick.items_requested_delta.push(self.target_generic_task_id);
            }
        } else {
            tick.items_requested_delta.push(self.target_generic_task_id);
        }

        self.window_open = false;
        self.time_scale = 1.0;
        tick
    }

    /// The "Refuse" button in `TaskWindowScript.Update`.
    pub fn refuse(&mut self) -> TaskWindowTick {
        self.window_open = false;
        self.time_scale = 1.0;
        TaskWindowTick {
            window_open: Some(false),
            time_scale: Some(1.0),
            refused_student: Some(self.student_id),
            talk_timer: Some(100.0),
            interaction: Some(StudentInteractionType::GivingTask),
            task_phase: Some(0),
            pestered_delta: 5,
            ..Default::default()
        }
    }

    /// `TaskWindowScript.UpdateTaskObjects`.  Returns whether
    /// `SewingMachine.Check` was set.
    fn update_task_objects(&self, _student_id: usize) -> bool {
        !self.eighties && self.student_id == 30
    }

    /// The completion-letter animation in `TaskWindowScript.Update`.
    ///
    /// `letter_12_y` is the local Y position of `TaskCompleteLetters[12]`;
    /// the animation finishes once it drops below -725.
    pub fn update(&mut self, delta: f32, letter_12_y: f32) -> TaskWindowTick {
        let mut tick = TaskWindowTick::default();
        if !self.task_complete {
            return tick;
        }

        if self.true_timer == 0.0 {
            tick.play_jingle = true;
        }
        self.true_timer += delta;
        self.timer += delta;

        if self.id < self.letters_len && self.timer > 0.05 {
            tick.activated_letters.push(self.id);
            self.timer = 0.0;
            self.id += 1;
        }

        if letter_12_y >= -725.0 {
            return tick;
        }

        tick.returned_letters = true;
        if self.eighties && !eighties_unique_task(self.student_id) {
            tick.items_requested_decrements
                .push(self.target_generic_task_id);
            tick.items_collected_decrements
                .push(self.target_generic_task_id);
        }
        tick.completed_student = Some(self.student_id);
        tick.task_check = Some(self.task_check());
        tick.dialogue_wheel_end = true;

        self.task_complete = false;
        self.true_timer = 0.0;
        self.timer = 0.0;
        self.id = 0;
        tick
    }

    /// `TaskWindowScript.TaskCheck`.
    pub fn task_check(&mut self) -> TaskCheckTick {
        let mut tick = TaskCheckTick::default();
        let mut generic = self.generic_check(self.student_id);
        if self.custom_mode {
            generic = true;
        }

        if generic {
            if !self.eighties {
                tick.book_cleared = true;
                tick.check_out_book_prompt_update = true;
            } else if self.target_generic_task_id == 3 {
                tick.task_scarf_active = true;
                tick.randomize_scarf_color = true;
            }
            self.generic = false;
        } else if !self.eighties {
            if self.student_id == 37 {
                tick.male_accessory_1_active = true;
            }
        } else if self.student_id == 11 {
            tick.stockings = Some("ShortPink");
            tick.put_on_stockings = true;
        } else if self.student_id == 15 {
            tick.money_delta = -1000.0;
            tick.update_money = true;
        }

        tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::StudentInteractionType;
    use crate::prefs;

    fn fresh() -> TaskWindow {
        prefs::reset();
        game_globals::set_profile(1);
        game_globals::set_eighties(false);
        game_globals::set_custom_mode(false);
        TaskWindow::new()
    }

    #[test]
    fn start_reads_globals_and_closes_the_window() {
        let mut window = fresh();
        game_globals::set_eighties(true);
        game_globals::set_custom_mode(true);
        window.window_open = true;

        window.start();

        assert!(window.eighties);
        assert!(window.custom_mode);
        assert!(!window.window_open);
    }

    #[test]
    fn generic_check_distinguishes_unique_and_generic_tasks() {
        for id in MODERN_UNIQUE_TASKS {
            assert!(!generic_task(false, false, id), "student {id}");
        }
        assert!(generic_task(false, false, 5));
        assert!(generic_task(false, false, 82));

        assert!(!generic_task(true, false, 11));
        assert!(!generic_task(true, false, 20));
        assert!(!generic_task(true, false, 79));
        assert!(generic_task(true, false, 21));
        assert!(generic_task(true, false, 10));

        assert!(generic_task(true, true, 11));
        assert!(generic_task(true, true, 79));
        assert!(generic_task(true, true, 21));

        let mut window = fresh();
        window.eighties = true;
        assert!(!window.generic_check(12));
        assert!(!window.generic);
        assert!(window.generic_check(21));
        assert!(window.generic);
    }

    #[test]
    fn update_window_picks_the_generic_description_id() {
        let mut window = fresh();
        window.eighties = true;
        let mut generic_task_ids = BTreeMap::new();
        generic_task_ids.insert(21, 4);

        let tick = window.update_window(21, &generic_task_ids);

        assert_eq!(tick.display_id, Some(4));
        assert_eq!(tick.generic, Some(true));
        assert_eq!(tick.student_id, Some(21));
        assert_eq!(tick.time_scale, Some(0.0001));
        assert_eq!(window.student_id, 21);
        assert_eq!(window.target_generic_task_id, 4);
        assert!(window.window_open);
        assert_eq!(window.time_scale, 0.0001);
        assert!(!window.generic);
    }

    #[test]
    fn update_window_uses_zero_for_modern_generic_tasks() {
        let mut window = fresh();
        let tick = window.update_window(5, &BTreeMap::new());

        assert_eq!(tick.display_id, Some(0));
        assert_eq!(tick.generic, Some(true));

        let tick = window.update_window(37, &BTreeMap::new());
        assert_eq!(tick.display_id, Some(37));
        assert_eq!(tick.generic, Some(false));
    }

    #[test]
    fn accept_modern_task_updates_interaction_and_sewing_machine() {
        let mut window = fresh();
        window.update_window(30, &BTreeMap::new());

        let tick = window.accept();

        assert_eq!(tick.accepted_student, Some(30));
        assert_eq!(tick.talk_timer, Some(100.0));
        assert_eq!(tick.interaction, Some(StudentInteractionType::GivingTask));
        assert_eq!(tick.task_phase, Some(4));
        assert_eq!(tick.task_rejected, Some(0));
        assert_eq!(tick.update_task_objects, Some(30));
        assert!(tick.sewing_machine_check);
        assert!(tick.items_requested_delta.is_empty());
        assert_eq!(tick.time_scale, Some(1.0));
        assert!(!window.window_open);
    }

    #[test]
    fn accept_eighties_task_requests_generic_items() {
        let mut window = fresh();
        window.eighties = true;
        let mut generic_task_ids = BTreeMap::new();
        generic_task_ids.insert(21, 7);
        generic_task_ids.insert(12, 4);

        window.update_window(21, &generic_task_ids);
        let tick = window.accept();
        assert_eq!(tick.items_requested_delta, vec![7]);

        window.update_window(12, &generic_task_ids);
        let tick = window.accept();
        assert!(tick.items_requested_delta.is_empty());

        window.custom_mode = true;
        window.update_window(12, &generic_task_ids);
        let tick = window.accept();
        assert_eq!(tick.items_requested_delta, vec![4]);
    }

    #[test]
    fn refuse_task_resets_phase_and_increases_pestered() {
        let mut window = fresh();
        window.update_window(4, &BTreeMap::new());

        let tick = window.refuse();

        assert_eq!(tick.refused_student, Some(4));
        assert_eq!(tick.talk_timer, Some(100.0));
        assert_eq!(tick.interaction, Some(StudentInteractionType::GivingTask));
        assert_eq!(tick.task_phase, Some(0));
        assert_eq!(tick.pestered_delta, 5);
        assert_eq!(tick.time_scale, Some(1.0));
        assert!(!window.window_open);
    }

    #[test]
    fn completion_animation_reveals_letters_and_finishes() {
        let mut window = fresh();
        window.student_id = 21;
        window.task_complete = true;

        let first = window.update(0.1, 0.0);
        assert!(first.play_jingle);
        assert_eq!(first.activated_letters, vec![0]);
        assert_eq!(first.completed_student, None);
        assert!(window.task_complete);
        assert_eq!(window.id, 1);

        let done = window.update(0.1, -800.0);
        assert!(!done.play_jingle);
        assert_eq!(done.activated_letters, vec![1]);
        assert!(done.returned_letters);
        assert!(done.dialogue_wheel_end);
        assert_eq!(done.completed_student, Some(21));
        assert!(done.task_check.is_some());
        assert!(!window.task_complete);
        assert_eq!(window.id, 0);
        assert_eq!(window.timer, 0.0);
        assert_eq!(window.true_timer, 0.0);
    }

    #[test]
    fn completion_eighties_generic_task_decrements_items() {
        let mut window = fresh();
        window.eighties = true;
        window.student_id = 21;
        window.target_generic_task_id = 7;
        window.task_complete = true;

        let tick = window.update(0.1, -800.0);

        assert_eq!(tick.items_requested_decrements, vec![7]);
        assert_eq!(tick.items_collected_decrements, vec![7]);
    }

    #[test]
    fn task_check_applies_generic_and_unique_rewards() {
        let mut window = fresh();
        window.student_id = 5;
        let tick = window.task_check();
        assert!(tick.book_cleared);
        assert!(tick.check_out_book_prompt_update);

        window.student_id = 37;
        let tick = window.task_check();
        assert!(tick.male_accessory_1_active);

        window.eighties = true;
        window.target_generic_task_id = 3;
        window.student_id = 21;
        let tick = window.task_check();
        assert!(tick.task_scarf_active);
        assert!(tick.randomize_scarf_color);

        window.student_id = 11;
        let tick = window.task_check();
        assert_eq!(tick.stockings, Some("ShortPink"));
        assert!(tick.put_on_stockings);

        window.student_id = 15;
        let tick = window.task_check();
        assert_eq!(tick.money_delta, -1000.0);
        assert!(tick.update_money);
    }

    #[test]
    fn custom_mode_turns_unique_modern_tasks_into_generic_ones() {
        let mut window = fresh();
        window.custom_mode = true;
        window.student_id = 37;

        let tick = window.task_check();

        assert!(tick.book_cleared);
        assert!(!tick.male_accessory_1_active);
    }
}
