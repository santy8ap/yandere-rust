//! Port of `Stance.cs`.

use serde::{Deserialize, Serialize};

use crate::enums::StanceType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stance {
    current: StanceType,
    previous: StanceType,
}

impl Stance {
    pub fn new(initial_stance: StanceType) -> Self {
        Self {
            current: initial_stance,
            previous: initial_stance,
        }
    }

    pub fn current(&self) -> StanceType {
        self.current
    }

    /// The C# setter always records the old value, even when it is unchanged.
    pub fn set_current(&mut self, value: StanceType) {
        self.previous = self.current;
        self.current = value;
    }

    pub fn previous(&self) -> StanceType {
        self.previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_previous() {
        let mut stance = Stance::new(StanceType::Standing);
        stance.set_current(StanceType::Crouching);
        assert_eq!(stance.previous(), StanceType::Standing);
        stance.set_current(StanceType::Crouching);
        assert_eq!(stance.previous(), StanceType::Crouching);
    }
}
