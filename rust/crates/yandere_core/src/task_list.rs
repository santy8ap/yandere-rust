//! Engine-independent port of `TaskListScript.cs`.
//!
//! The task list is the pause-menu page that shows all 100 student tasks in a
//! scrolling 16-row window.  It handles the held-key repeat, builds the
//! "Undiscovered Task" / "<student>'s Task" labels and selects the portrait,
//! icon and description shown by the task window.  Textures and prompt-bar
//! widgets are returned as [`TaskListInfo`] values.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::task_window::generic_task;

/// `TaskListScript.Limit`.
pub const TASK_LIST_LIMIT: usize = 84;
/// Number of rows visible at once (`ID` wraps from 16 back to 1).
pub const TASK_LIST_ROWS: usize = 16;

/// Input state for one `TaskListScript.Update` call.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskListInput {
    pub up: bool,
    pub down: bool,
    pub tapped_up: bool,
    pub tapped_down: bool,
    pub delta: f32,
}

/// Result of navigating the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskListTick {
    pub id: usize,
    pub list_position: usize,
    /// 1-based task index (`ID + ListPosition`).
    pub selected_index: usize,
    pub held_up: f32,
    pub held_down: f32,
    pub moved: bool,
    pub refresh_list: bool,
    pub refresh_info: bool,
}

/// One visible row built by `UpdateTaskList`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskListLabel {
    /// 1-based task index.
    pub index: usize,
    pub text: String,
    pub checkmark: bool,
}

/// Data `UpdateTaskInfo` hands to the portrait/icon/description widgets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskListInfo {
    /// `Highlight.localPosition.y`.
    pub highlight_y: f32,
    /// Local `ID` used to index descriptions, icons and portraits.
    pub display_id: usize,
    pub generic: bool,
    pub undiscovered: bool,
    pub tutorials: bool,
    /// `"Visit Profile"` for discovered tasks, empty otherwise.
    pub prompt_label: Option<&'static str>,
    /// `"1989"` / `"Custom"` for the portrait folder, `None` in modern mode.
    pub portrait_folder: Option<&'static str>,
}

/// Result of `TaskListScript.Exit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskListExitTick {
    pub clear_buttons: bool,
    pub label_accept: &'static str,
    pub label_back: &'static str,
    pub label_choose: &'static str,
    pub sideways: bool,
    pub pressed_b: bool,
    pub main_menu_active: bool,
    pub window_active: bool,
}

/// Port of `TaskListScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskList {
    pub held_up: f32,
    pub held_down: f32,
    pub list_position: usize,
    pub limit: usize,
    /// `ID`: row number `1..16`.
    pub id: usize,
    pub tutorials: bool,
    pub eighties: bool,
    pub custom_mode: bool,
}

impl Default for TaskList {
    fn default() -> Self {
        Self {
            held_up: 0.0,
            held_down: 0.0,
            list_position: 0,
            limit: TASK_LIST_LIMIT,
            id: 1,
            tutorials: false,
            eighties: false,
            custom_mode: false,
        }
    }
}

impl TaskList {
    pub fn new() -> Self {
        Self::default()
    }

    /// 1-based task index selected by the highlight.
    pub fn selected_index(&self) -> usize {
        self.id + self.list_position
    }

    /// `TaskListScript.Update` navigation half.
    pub fn update(&mut self, input: TaskListInput) -> TaskListTick {
        if input.up {
            self.held_up += input.delta;
        } else {
            self.held_up = 0.0;
        }
        if input.down {
            self.held_down += input.delta;
        } else {
            self.held_down = 0.0;
        }

        let mut tick = TaskListTick {
            id: self.id,
            list_position: self.list_position,
            selected_index: self.selected_index(),
            held_up: self.held_up,
            held_down: self.held_down,
            ..Default::default()
        };

        if input.tapped_up || self.held_up > 0.5 {
            if self.held_up > 0.5 {
                self.held_up = 0.45;
            }
            self.move_up();
            tick.moved = true;
        }

        if input.tapped_down || self.held_down > 0.5 {
            if self.held_down > 0.5 {
                self.held_down = 0.45;
            }
            self.move_down();
            tick.moved = true;
        }

        tick.id = self.id;
        tick.list_position = self.list_position;
        tick.selected_index = self.selected_index();
        tick.held_up = self.held_up;
        tick.held_down = self.held_down;
        tick.refresh_list = tick.moved;
        tick.refresh_info = tick.moved;
        tick
    }

    fn move_up(&mut self) {
        if self.id == 1 {
            if self.list_position == 0 {
                self.list_position = self.limit.saturating_sub(TASK_LIST_ROWS);
                self.id = TASK_LIST_ROWS;
            } else {
                self.list_position -= 1;
            }
        } else {
            self.id -= 1;
        }
    }

    fn move_down(&mut self) {
        if self.id == TASK_LIST_ROWS {
            self.list_position += 1;
            if self.id + self.list_position > self.limit {
                self.list_position = 0;
                self.id = 1;
            }
        } else {
            self.id += 1;
        }
    }

    /// `TaskListScript.UpdateTaskList`.
    pub fn update_task_list(
        &self,
        task_status: &[i32],
        student_names: &[String],
        tutorial_names: &[String],
        label_count: usize,
    ) -> Vec<TaskListLabel> {
        let mut labels = Vec::new();
        if self.tutorials {
            for j in 1..label_count {
                let index = j + self.list_position;
                let text = tutorial_names.get(index).cloned().unwrap_or_default();
                labels.push(TaskListLabel {
                    index,
                    text,
                    checkmark: false,
                });
            }
            return labels;
        }

        for j in 1..label_count {
            let index = j + self.list_position;
            let status = task_status.get(index).copied().unwrap_or(0);
            let text = if status == 0 {
                format!("Undiscovered Task #{index}")
            } else {
                format!(
                    "{}'s Task",
                    student_names.get(index).map(String::as_str).unwrap_or("")
                )
            };
            labels.push(TaskListLabel {
                index,
                text,
                checkmark: status == 3,
            });
        }
        labels
    }

    /// `TaskListScript.UpdateTaskInfo`.
    pub fn update_task_info(
        &self,
        task_status: &[i32],
        generic_task_ids: &BTreeMap<usize, usize>,
    ) -> TaskListInfo {
        let index = self.selected_index();
        let mut info = TaskListInfo {
            highlight_y: 200.0 - 25.0 * self.id as f32,
            display_id: index,
            tutorials: self.tutorials,
            ..Default::default()
        };

        if self.tutorials {
            return info;
        }

        if task_status.get(index).copied().unwrap_or(0) == 0 {
            info.undiscovered = true;
            return info;
        }

        info.generic = generic_task(self.eighties, self.custom_mode, index);
        if info.generic {
            if self.eighties {
                info.display_id = generic_task_ids.get(&index).copied().unwrap_or(0);
            } else {
                info.display_id = 0;
            }
        }
        info.prompt_label = Some("Visit Profile");
        if self.eighties {
            info.portrait_folder = Some(if self.custom_mode { "Custom" } else { "1989" });
        }
        info
    }

    /// `TaskListScript.Exit`.
    pub fn exit(&self) -> TaskListExitTick {
        TaskListExitTick {
            clear_buttons: true,
            label_accept: "Accept",
            label_back: "Back",
            label_choose: "Choose",
            sideways: false,
            pressed_b: true,
            main_menu_active: true,
            window_active: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Vec<String> {
        (0..101).map(|i| format!("Student{i}")).collect()
    }

    #[test]
    fn navigation_wraps_at_the_top_and_bottom() {
        let mut list = TaskList::new();

        list.update(TaskListInput {
            tapped_up: true,
            ..Default::default()
        });
        assert_eq!(list.id, 16);
        assert_eq!(list.list_position, 68);
        assert_eq!(list.selected_index(), 84);

        list.update(TaskListInput {
            tapped_down: true,
            ..Default::default()
        });
        assert_eq!(list.id, 1);
        assert_eq!(list.list_position, 0);
        assert_eq!(list.selected_index(), 1);

        list.update(TaskListInput {
            tapped_down: true,
            ..Default::default()
        });
        assert_eq!(list.id, 2);
        assert_eq!(list.selected_index(), 2);
    }

    #[test]
    fn held_keys_repeat_after_half_a_second() {
        let mut list = TaskList::new();

        let tick = list.update(TaskListInput {
            up: true,
            delta: 0.6,
            ..Default::default()
        });
        assert!(tick.moved);
        assert_eq!(list.held_up, 0.45);

        let tick = list.update(TaskListInput {
            up: true,
            delta: 0.1,
            ..Default::default()
        });
        assert!(tick.moved);
        assert_eq!(list.held_up, 0.45);

        list.update(TaskListInput {
            delta: 0.1,
            ..Default::default()
        });
        assert_eq!(list.held_up, 0.0);
    }

    #[test]
    fn update_task_list_marks_undiscovered_and_completed_tasks() {
        let list = TaskList::new();
        let mut status = vec![0; 101];
        status[1] = 1;
        status[2] = 3;

        let labels = list.update_task_list(&status, &names(), &[], 4);

        assert_eq!(labels.len(), 3);
        assert_eq!(labels[0].index, 1);
        assert_eq!(labels[0].text, "Student1's Task");
        assert!(!labels[0].checkmark);
        assert_eq!(labels[1].text, "Student2's Task");
        assert!(labels[1].checkmark);
        assert_eq!(labels[2].text, "Undiscovered Task #3");
    }

    #[test]
    fn tutorial_list_uses_tutorial_names() {
        let mut list = TaskList::new();
        list.tutorials = true;
        list.list_position = 2;
        let tutorials: Vec<String> = ["zero", "one", "two", "three", "four"]
            .into_iter()
            .map(String::from)
            .collect();

        let labels = list.update_task_list(&[], &[], &tutorials, 3);

        assert_eq!(labels[0].text, "three");
        assert_eq!(labels[1].text, "four");
        assert_eq!(labels[0].index, 3);
    }

    #[test]
    fn update_task_info_modern_generic_uses_description_zero() {
        let mut list = TaskList::new();
        list.id = 5;
        list.list_position = 0;
        let mut status = vec![0; 101];
        status[5] = 1;

        let info = list.update_task_info(&status, &BTreeMap::new());

        assert_eq!(info.highlight_y, 200.0 - 25.0 * 5.0);
        assert_eq!(info.display_id, 0);
        assert!(info.generic);
        assert!(!info.undiscovered);
        assert_eq!(info.prompt_label, Some("Visit Profile"));
        assert_eq!(info.portrait_folder, None);
    }

    #[test]
    fn update_task_info_keeps_unique_student_descriptions() {
        let mut list = TaskList::new();
        list.id = 4;
        let mut status = vec![0; 101];
        status[4] = 1;

        let info = list.update_task_info(&status, &BTreeMap::new());

        assert_eq!(info.display_id, 4);
        assert!(!info.generic);
    }

    #[test]
    fn update_task_info_eighties_generic_uses_generic_id() {
        let mut list = TaskList::new();
        list.eighties = true;
        list.id = 21;
        let mut status = vec![0; 101];
        status[21] = 1;
        let mut generic_ids = BTreeMap::new();
        generic_ids.insert(21, 7);

        let info = list.update_task_info(&status, &generic_ids);

        assert_eq!(info.display_id, 7);
        assert!(info.generic);
        assert_eq!(info.portrait_folder, Some("1989"));
    }

    #[test]
    fn update_task_info_undiscovered_task_has_no_prompt() {
        let mut list = TaskList::new();
        list.id = 6;
        let status = vec![0; 101];

        let info = list.update_task_info(&status, &BTreeMap::new());

        assert!(info.undiscovered);
        assert_eq!(info.display_id, 6);
        assert_eq!(info.prompt_label, None);
    }

    #[test]
    fn custom_eighties_mode_uses_the_custom_portrait_folder() {
        let mut list = TaskList::new();
        list.eighties = true;
        list.custom_mode = true;
        list.id = 21;
        let mut status = vec![0; 101];
        status[21] = 1;

        let info = list.update_task_info(&status, &BTreeMap::new());

        assert_eq!(info.portrait_folder, Some("Custom"));
    }

    #[test]
    fn exit_restores_the_pause_menu_prompt_bar() {
        let list = TaskList::new();

        let exit = list.exit();

        assert!(exit.clear_buttons);
        assert_eq!(exit.label_accept, "Accept");
        assert_eq!(exit.label_back, "Back");
        assert_eq!(exit.label_choose, "Choose");
        assert!(!exit.sideways);
        assert!(exit.pressed_b);
        assert!(exit.main_menu_active);
        assert!(!exit.window_active);
    }
}
