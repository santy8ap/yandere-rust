//! Ported from ClassScript (Assembly-CSharp.dll)
//! School class scheduling and attendance system.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassScript {
    pub class_period: i32,
    pub day_of_week: i32,
    pub is_lunchtime: bool,
    pub is_cleaning_time: bool,
    pub timer: f32,
    pub time_limit: f32,
    pub class_in_session: bool,
}

impl Default for ClassScript {
    fn default() -> Self {
        Self {
            class_period: 0,
            day_of_week: 1,
            is_lunchtime: false,
            is_cleaning_time: false,
            timer: 0.0,
            time_limit: 0.0,
            class_in_session: false,
        }
    }
}

impl ClassScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_class(&mut self, period: i32, day: i32) {
        self.class_period = period;
        self.day_of_week = day;
        self.class_in_session = true;
        self.timer = 0.0;
    }

    pub fn end_class(&mut self) {
        self.class_in_session = false;
        self.timer = 0.0;
    }

    pub fn set_lunchtime(&mut self, is_lunch: bool) {
        self.is_lunchtime = is_lunch;
    }

    pub fn set_cleaning_time(&mut self, is_cleaning: bool) {
        self.is_cleaning_time = is_cleaning;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_default_not_in_session() {
        let class = ClassScript::new();
        assert!(!class.class_in_session);
        assert!(!class.is_lunchtime);
    }

    #[test]
    fn start_and_end_class() {
        let mut class = ClassScript::new();
        class.start_class(3, 2);
        assert!(class.class_in_session);
        assert_eq!(class.class_period, 3);
        assert_eq!(class.day_of_week, 2);

        class.end_class();
        assert!(!class.class_in_session);
    }
}