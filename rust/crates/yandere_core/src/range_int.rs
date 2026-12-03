//! Port of `RangeInt.cs` (a value that wraps between `min` and `max`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RangeInt {
    value: i32,
    min: i32,
    max: i32,
}

impl RangeInt {
    pub fn new(value: i32, min: i32, max: i32) -> Self {
        Self { value, min, max }
    }

    /// `RangeInt(int min, int max) : this(min, min, max)`.
    pub fn from_range(min: i32, max: i32) -> Self {
        Self::new(min, min, max)
    }

    pub fn value(&self) -> i32 {
        self.value
    }

    pub fn set_value(&mut self, value: i32) {
        self.value = value;
    }

    pub fn min(&self) -> i32 {
        self.min
    }

    pub fn max(&self) -> i32 {
        self.max
    }

    pub fn next(&self) -> i32 {
        if self.value != self.max {
            self.value + 1
        } else {
            self.min
        }
    }

    pub fn previous(&self) -> i32 {
        if self.value != self.min {
            self.value - 1
        } else {
            self.max
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_both_ends() {
        let mut range = RangeInt::from_range(1, 3);
        assert_eq!(range.value(), 1);
        assert_eq!(range.previous(), 3);
        assert_eq!(range.next(), 2);
        range.set_value(3);
        assert_eq!(range.next(), 1);
        assert_eq!(range.previous(), 2);
    }
}
