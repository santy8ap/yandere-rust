//! Engine-independent port of `TaskPickupScript.cs`.
//!
//! This tiny component sits on the task props that are completed by picking
//! them up.  When its prompt circle is empty it asks the task manager to
//! re-check every pickup, and the bra prop also unlocks the bra in the
//! player's inventory.

use serde::{Deserialize, Serialize};

/// Mutations produced by one `TaskPickupScript.Update`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaskPickupTick {
    /// `TaskManager.CheckTaskPickups()`.
    pub check_task_pickups: bool,
    /// `Yandere.Inventory.Bra = true` (only for task object 25).
    pub bra: bool,
}

/// Port of `TaskPickupScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskPickup {
    pub task_object_id: usize,
    /// `Prompt.Circle[ButtonID]` selected by the component.
    pub button_id: usize,
}

impl Default for TaskPickup {
    fn default() -> Self {
        Self {
            task_object_id: 0,
            button_id: 3,
        }
    }
}

impl TaskPickup {
    pub fn new(task_object_id: usize) -> Self {
        Self {
            task_object_id,
            ..Self::default()
        }
    }

    /// `TaskPickupScript.Update`.
    ///
    /// `circle_fill` is `Prompt.Circle[ButtonID].fillAmount`.
    pub fn update(&self, circle_fill: f32) -> TaskPickupTick {
        if circle_fill != 0.0 {
            return TaskPickupTick::default();
        }

        TaskPickupTick {
            check_task_pickups: true,
            bra: self.task_object_id == 25,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partially_filled_prompt_does_nothing() {
        let pickup = TaskPickup::new(4);

        let tick = pickup.update(0.5);

        assert_eq!(tick, TaskPickupTick::default());
    }

    #[test]
    fn an_empty_prompt_checks_every_task_pickup() {
        let pickup = TaskPickup::new(4);

        let tick = pickup.update(0.0);

        assert!(tick.check_task_pickups);
        assert!(!tick.bra);
    }

    #[test]
    fn the_bra_prop_also_unlocks_the_bra() {
        let pickup = TaskPickup::new(25);

        let tick = pickup.update(0.0);

        assert!(tick.check_task_pickups);
        assert!(tick.bra);
    }

    #[test]
    fn other_task_props_do_not_unlock_the_bra() {
        let pickup = TaskPickup::new(37);

        let tick = pickup.update(0.0);

        assert!(tick.check_task_pickups);
        assert!(!tick.bra);
    }
}
