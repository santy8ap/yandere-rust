use serde::{Deserialize, Serialize};

// Ported from DelinquentScript (Assembly-CSharp.dll, token 0x020002c8)
// 62 fields, 6 methods. Evidence: ev_c080bce7951099449d5f89aec0f0ed0c28674e157aee5b53f045a66531dc6592

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DelinquentScript {
    pub target_rotation: crate::math::Quaternion,
    pub delinquent_manager: Option<usize>,
    pub yandere: Option<usize>,
    pub original_rotation: crate::math::Quaternion,
    pub look_at_target: crate::math::Vector3,
    pub character: Option<usize>,
    pub my_renderer: Option<usize>,
    pub my_weapon: Option<usize>,
    pub jukebox: Option<usize>,
    pub long_skirt: Option<usize>,
    pub eyes: Option<usize>,
    pub right_breast: Option<usize>,
    pub left_breast: Option<usize>,
    pub default: Option<usize>,
    pub weapon: Option<usize>,
    pub neck: Option<usize>,
    pub head: Option<usize>,
    pub planes: Vec<crate::math::Plane>,
    pub surprise_clips: Vec<usize>,
    pub threaten_clips: Vec<usize>,
    pub aggro_clips: Vec<usize>,
    pub shove_clips: Vec<usize>,
    pub case_clips: Vec<usize>,
    pub surprise_clip: Option<usize>,
    pub attack_clip: Option<usize>,
    pub crumple: Option<usize>,
    pub strike: Option<usize>,
    pub default_hair: Option<usize>,
    pub mask: Option<usize>,
    pub easter_hair: Option<usize>,
    pub bandanas: Option<usize>,
    pub hair_renderer: Option<usize>,
    pub hair_color: crate::math::Color,
    pub blond_thug_hair: Option<usize>,
    pub time_portal: Option<usize>,
    pub suck: bool,
    pub active: bool,
    pub aggro: bool,
    pub threaten: bool,
    pub patrolling: bool,
    pub attack_cooldown: f32,
    pub patrol_timer: f32,
    pub suspicion: f32,
}

impl Default for DelinquentScript {
    fn default() -> Self {
        Self {
            target_rotation: crate::math::Quaternion::identity(),
            delinquent_manager: None,
            yandere: None,
            original_rotation: crate::math::Quaternion::identity(),
            look_at_target: crate::math::Vector3::zero(),
            character: None,
            my_renderer: None,
            my_weapon: None,
            jukebox: None,
            long_skirt: None,
            eyes: None,
            right_breast: None,
            left_breast: None,
            default: None,
            weapon: None,
            neck: None,
            head: None,
            planes: Vec::new(),
            surprise_clips: Vec::new(),
            threaten_clips: Vec::new(),
            aggro_clips: Vec::new(),
            shove_clips: Vec::new(),
            case_clips: Vec::new(),
            surprise_clip: None,
            attack_clip: None,
            crumple: None,
            strike: None,
            default_hair: None,
            mask: None,
            easter_hair: None,
            bandanas: None,
            hair_renderer: None,
            hair_color: crate::math::Color::white(),
            blond_thug_hair: None,
            time_portal: None,
            suck: false,
            active: false,
            aggro: false,
            threaten: false,
            patrolling: false,
            attack_cooldown: 0.0,
            patrol_timer: 0.0,
            suspicion: 0.0,
        }
    }
}

impl DelinquentScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the delinquent's patrol behavior.
    pub fn start_patrol(&mut self) {
        self.active = true;
        self.patrolling = true;
        self.patrol_timer = 0.0;
    }

    /// Sets the delinquent to aggressive state.
    pub fn set_aggro(&mut self, value: bool) {
        self.aggro = value;
        if value {
            self.suspicion = 50.0;
        }
    }

    /// Handles a threaten interaction with the delinquent.
    pub fn threaten(&mut self) {
        self.threaten = true;
        self.suspicion = (self.suspicion + 20.0).min(100.0);
        self.attack_cooldown = 2.0;
    }

    /// Updates the delinquent AI each frame.
    pub fn update(&mut self, delta: f32) {
        if !self.active {
            return;
        }

        self.patrol_timer += delta;

        if self.attack_cooldown > 0.0 {
            self.attack_cooldown = (self.attack_cooldown - delta).max(0.0);
        }

        if self.suspicion > 0.0 {
            self.suspicion = (self.suspicion - delta * 5.0).max(0.0);
        }

        if self.aggro && self.attack_cooldown == 0.0 {
            self.attack_cooldown = 3.0;
        }
    }

    /// Returns whether the delinquent is currently aggressive.
    pub fn is_aggro(&self) -> bool {
        self.aggro
    }

    /// Returns whether the delinquent is patrolling.
    pub fn is_patrolling(&self) -> bool {
        self.patrolling
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delinquent_default_inactive() {
        let delinquent = DelinquentScript::new();
        assert!(!delinquent.active);
        assert!(!delinquent.is_aggro());
        assert!(!delinquent.is_patrolling());
        assert_eq!(delinquent.suspicion, 0.0);
    }

    #[test]
    fn delinquent_start_patrol() {
        let mut delinquent = DelinquentScript::new();
        delinquent.start_patrol();
        assert!(delinquent.active);
        assert!(delinquent.is_patrolling());
    }

    #[test]
    fn delinquent_set_aggro() {
        let mut delinquent = DelinquentScript::new();
        delinquent.set_aggro(true);
        assert!(delinquent.is_aggro());
        assert!((delinquent.suspicion - 50.0).abs() < f32::EPSILON);
    }

    #[test]
    fn delinquent_threaten() {
        let mut delinquent = DelinquentScript::new();
        delinquent.start_patrol();
        delinquent.threaten();
        assert!(delinquent.threaten);
        assert!(delinquent.suspicion > 0.0);
        assert!(delinquent.attack_cooldown > 0.0);
    }

    #[test]
    fn delinquent_cooldown_decreases() {
        let mut delinquent = DelinquentScript::new();
        delinquent.start_patrol();
        delinquent.attack_cooldown = 3.0;
        delinquent.update(1.0);
        assert!((delinquent.attack_cooldown - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn delinquent_suspicion_decays() {
        let mut delinquent = DelinquentScript::new();
        delinquent.start_patrol();
        delinquent.suspicion = 50.0;
        delinquent.update(1.0);
        assert!((delinquent.suspicion - 45.0).abs() < f32::EPSILON);
    }
}