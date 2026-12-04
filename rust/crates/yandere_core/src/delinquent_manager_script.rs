use serde::{Deserialize, Serialize};

// Ported from DelinquentManagerScript (Assembly-CSharp.dll, token 0x020002c6)
// 14 fields, 5 methods. Evidence: ev_bc8fa6affa138faa20bbbdd45b93cdab16c4294b8d387122d2bf61fcf063f2b1
// Delinquent manager: controls delinquent gang behavior, timing, and aggression phases.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DelinquentManagerScript {
    /// Unity `GameObject` handles are stored as stable indices; the Bevy layer
    /// owns the actual entities.
    pub delinquents: Option<usize>,
    pub rap_beat: Option<usize>,
    pub panel: Option<usize>,
    pub next_time: Vec<f32>,
    pub attacker: Option<usize>,
    pub mirror: Option<usize>,
    pub time_label: Option<usize>,
    pub clock: Option<usize>,
    pub circle: Option<usize>,
    pub speech_timer: f32,
    pub timer_max: f32,
    pub timer: f32,
    pub aggro: bool,
    pub phase: i32,
}

impl Default for DelinquentManagerScript {
    fn default() -> Self {
        Self {
            delinquents: None,
            rap_beat: None,
            panel: None,
            next_time: Vec::new(),
            attacker: None,
            mirror: None,
            time_label: None,
            clock: None,
            circle: None,
            speech_timer: 0.0,
            timer_max: 0.0,
            timer: 0.0,
            aggro: false,
            phase: 0,
        }
    }
}

impl DelinquentManagerScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the delinquent manager with the given number of delinquents.
    pub fn start_manager(&mut self, num_delinquents: i32) {
        self.next_time = vec![0.0; num_delinquents as usize];
        self.phase = 0;
        self.timer = 0.0;
        self.aggro = false;
    }

    /// Updates the delinquent manager each frame.
    pub fn update(&mut self, delta: f32) {
        if self.timer > 0.0 {
            self.timer = (self.timer - delta).max(0.0);
        }
        if self.speech_timer > 0.0 {
            self.speech_timer = (self.speech_timer - delta).max(0.0);
        }
    }

    /// Sets the delinquent manager to aggressive state.
    pub fn set_aggro(&mut self, value: bool) {
        self.aggro = value;
        if value {
            self.phase = 1;
            self.timer = self.timer_max;
        }
    }

    /// Advances to the next phase of delinquent behavior.
    pub fn advance_phase(&mut self) {
        self.phase += 1;
        self.timer = self.timer_max;
    }

    /// Returns whether the delinquents are currently aggressive.
    pub fn is_aggro(&self) -> bool {
        self.aggro
    }

    /// Returns the current phase.
    pub fn get_phase(&self) -> i32 {
        self.phase
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delinquent_manager_default_inactive() {
        let dm = DelinquentManagerScript::new();
        assert!(!dm.is_aggro());
        assert_eq!(dm.get_phase(), 0);
        assert_eq!(dm.timer, 0.0);
    }

    #[test]
    fn delinquent_manager_start() {
        let mut dm = DelinquentManagerScript::new();
        dm.start_manager(5);
        assert_eq!(dm.next_time.len(), 5);
        assert_eq!(dm.phase, 0);
    }

    #[test]
    fn delinquent_manager_set_aggro() {
        let mut dm = DelinquentManagerScript::new();
        dm.timer_max = 10.0;
        dm.set_aggro(true);
        assert!(dm.is_aggro());
        assert_eq!(dm.get_phase(), 1);
        assert_eq!(dm.timer, 10.0);
    }

    #[test]
    fn delinquent_manager_advance_phase() {
        let mut dm = DelinquentManagerScript::new();
        dm.advance_phase();
        assert_eq!(dm.get_phase(), 1);
        dm.advance_phase();
        assert_eq!(dm.get_phase(), 2);
    }

    #[test]
    fn delinquent_manager_timer_decreases() {
        let mut dm = DelinquentManagerScript::new();
        dm.timer = 5.0;
        dm.update(2.0);
        assert!((dm.timer - 3.0).abs() < f32::EPSILON);
    }
}