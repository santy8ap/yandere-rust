//! Port of `Timer.cs`.

use serde::{Deserialize, Serialize};

use crate::math::clamp01;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    current_seconds: f32,
    target_seconds: f32,
}

impl Timer {
    pub fn new(target_seconds: f32) -> Self {
        Self {
            current_seconds: 0.0,
            target_seconds,
        }
    }

    pub fn current_seconds(&self) -> f32 {
        self.current_seconds
    }

    pub fn target_seconds(&self) -> f32 {
        self.target_seconds
    }

    pub fn is_done(&self) -> bool {
        self.current_seconds >= self.target_seconds
    }

    /// `Mathf.Clamp01(currentSeconds / targetSeconds)`; a zero target yields
    /// NaN (0/0) or 1 (x/0 = inf), exactly like the original.
    pub fn progress(&self) -> f32 {
        clamp01(self.current_seconds / self.target_seconds)
    }

    pub fn reset(&mut self) {
        self.current_seconds = 0.0;
    }

    pub fn subtract_target(&mut self) {
        self.current_seconds -= self.target_seconds;
    }

    pub fn tick(&mut self, dt: f32) {
        self.current_seconds += dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_and_wraps() {
        let mut timer = Timer::new(2.0);
        assert!(!timer.is_done());
        timer.tick(1.0);
        assert_eq!(timer.progress(), 0.5);
        timer.tick(1.5);
        assert!(timer.is_done());
        assert_eq!(timer.progress(), 1.0);
        timer.subtract_target();
        assert_eq!(timer.current_seconds(), 0.5);
        timer.reset();
        assert_eq!(timer.current_seconds(), 0.0);
    }
}
