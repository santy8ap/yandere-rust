//! Engine-independent port of `ModernRivalTaskScript.cs`.
//!
//! In modern mode this component waits for Amai's plate prompt and then hands
//! the plate to the pickup script so it can be carried to the rival.

use serde::{Deserialize, Serialize};

/// Mutations produced by one `ModernRivalTaskScript.Update`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModernRivalTaskTick {
    /// `AmaiPlate.SetActive(value)`.
    pub amai_plate_active: Option<bool>,
    /// `AmaiPlatePickUp.Start()`.
    pub start_pickup: bool,
    /// `AmaiPlatePickUp.BePickedUp()`.
    pub be_picked_up: bool,
    /// `gameObject.SetActive(value)`.
    pub component_active: Option<bool>,
}

/// Port of `ModernRivalTaskScript`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModernRivalTask {
    pub rival_id: usize,
    pub component_active: bool,
}

impl Default for ModernRivalTask {
    fn default() -> Self {
        Self {
            rival_id: 0,
            component_active: true,
        }
    }
}

impl ModernRivalTask {
    pub fn new(rival_id: usize) -> Self {
        Self {
            rival_id,
            ..Self::default()
        }
    }

    /// `ModernRivalTaskScript.Update`.
    ///
    /// `circle0_fill` is `Prompt.Circle[0].fillAmount`.
    pub fn update(&mut self, circle0_fill: f32) -> ModernRivalTaskTick {
        if circle0_fill != 0.0 || self.rival_id != 12 || !self.component_active {
            return ModernRivalTaskTick::default();
        }

        self.component_active = false;
        ModernRivalTaskTick {
            amai_plate_active: Some(true),
            start_pickup: true,
            be_picked_up: true,
            component_active: Some(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amai_plate_is_given_to_the_pickup_script() {
        let mut task = ModernRivalTask::new(12);

        let tick = task.update(0.0);

        assert_eq!(tick.amai_plate_active, Some(true));
        assert!(tick.start_pickup);
        assert!(tick.be_picked_up);
        assert_eq!(tick.component_active, Some(false));
        assert!(!task.component_active);
    }

    #[test]
    fn a_partially_filled_prompt_does_nothing() {
        let mut task = ModernRivalTask::new(12);

        let tick = task.update(0.5);

        assert_eq!(tick, ModernRivalTaskTick::default());
        assert!(task.component_active);
    }

    #[test]
    fn another_rival_does_not_receive_the_plate() {
        let mut task = ModernRivalTask::new(11);

        let tick = task.update(0.0);

        assert_eq!(tick, ModernRivalTaskTick::default());
        assert!(task.component_active);
    }

    #[test]
    fn a_disabled_component_never_fires_again() {
        let mut task = ModernRivalTask::new(12);
        task.update(0.0);

        let tick = task.update(0.0);

        assert_eq!(tick, ModernRivalTaskTick::default());
    }
}
