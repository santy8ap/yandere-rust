//! Engine-independent ports of `CreditsLabelScript.cs` and
//! `MusicCreditScript.cs`.
//!
//! `CreditsLabelScript` rotates a label from -90° to 90° while moving it
//! upwards and destroys it afterwards.  `MusicCreditScript` slides a song /
//! band credit in from the right, then lets it drift off-screen.  Both are
//! tiny `MonoBehaviour`s; this module keeps their exact frame-rate-dependent
//! math so the Bevy layer only has to copy the resulting transforms.

use serde::{Deserialize, Serialize};

use crate::math::{lerp, Vector3};

/// Port of `CreditsLabelScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreditsLabel {
    pub rotation_speed: f32,
    pub movement_speed: f32,
    pub rotation: f32,
    pub local_position: Vector3,
    pub local_euler_angles: Vector3,
    pub destroyed: bool,
}

impl CreditsLabel {
    /// `CreditsLabelScript.Start` plus the scene-provided transform.
    pub fn new(
        rotation_speed: f32,
        movement_speed: f32,
        local_position: Vector3,
        local_euler_angles: Vector3,
    ) -> Self {
        let mut label = Self {
            rotation_speed,
            movement_speed,
            rotation: -90.0,
            local_position,
            local_euler_angles,
            destroyed: false,
        };
        label.local_euler_angles.y = label.rotation;
        label
    }

    /// `CreditsLabelScript.Update`.
    pub fn update(&mut self, delta_time: f32) {
        self.rotation += delta_time * self.rotation_speed;
        self.local_euler_angles.y = self.rotation;
        self.local_position.y += delta_time * self.movement_speed;

        if self.rotation > 90.0 {
            self.destroyed = true;
        }
    }
}

/// Port of `MusicCreditScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MusicCredit {
    pub slide: bool,
    pub timer: f32,
    pub local_position: Vector3,
    pub sprite_enabled: bool,
}

impl MusicCredit {
    /// `MusicCreditScript.Start`.
    pub fn new(y: f32, z: f32) -> Self {
        Self {
            slide: false,
            timer: 0.0,
            local_position: Vector3::new(400.0, y, z),
            sprite_enabled: false,
        }
    }

    /// `MusicCreditScript.Update`.
    pub fn update(&mut self, delta_time: f32) {
        if !self.slide {
            return;
        }

        self.timer += delta_time;
        if self.timer < 5.0 {
            self.local_position.x = lerp(self.local_position.x, 0.0, delta_time * 10.0);
            return;
        }

        // The original is frame-rate dependent here: one second of movement
        // plus 1% of the current x per millisecond of delta time.
        self.local_position.x += delta_time;
        self.local_position.x += self.local_position.x.abs() * 0.01 * (delta_time * 1000.0);

        if self.local_position.x > 400.0 {
            self.local_position.x = 400.0;
            self.sprite_enabled = false;
            self.slide = false;
            self.timer = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credits_label_rotates_moves_and_destroys_itself() {
        let mut label = CreditsLabel::new(
            180.0,
            2.0,
            Vector3::new(0.0, 10.0, 0.0),
            Vector3::new(0.0, 0.0, 0.0),
        );
        assert_eq!(label.rotation, -90.0);
        assert_eq!(label.local_euler_angles.y, -90.0);

        label.update(1.0);
        assert_eq!(label.rotation, 90.0);
        assert_eq!(label.local_position.y, 12.0);
        assert!(!label.destroyed);

        label.update(0.1);
        assert!(label.rotation > 90.0);
        assert!(label.destroyed);
    }

    #[test]
    fn music_credit_starts_off_screen_and_does_nothing_until_it_slides() {
        let mut credit = MusicCredit::new(5.0, 0.0);
        assert_eq!(credit.local_position, Vector3::new(400.0, 5.0, 0.0));
        assert!(!credit.sprite_enabled);

        credit.update(0.1);
        assert_eq!(credit.local_position.x, 400.0);
        assert_eq!(credit.timer, 0.0);
    }

    #[test]
    fn music_credit_slides_in_then_drifts_away_and_resets() {
        let mut credit = MusicCredit::new(0.0, 0.0);
        credit.slide = true;

        credit.update(0.1);
        assert_eq!(credit.timer, 0.1);
        assert_eq!(credit.local_position.x, 0.0);

        credit.update(4.8);
        assert_eq!(credit.timer, 4.9);
        assert_eq!(credit.local_position.x, 0.0);

        credit.update(0.2);
        assert_eq!(credit.timer, 5.1);
        // 0.2 + |0.2| * 0.01 * 200 = 0.6
        assert!((credit.local_position.x - 0.6).abs() < 1e-6);

        credit.local_position.x = 399.0;
        credit.timer = 6.0;
        credit.sprite_enabled = true;
        credit.update(0.1);
        assert_eq!(credit.local_position.x, 400.0);
        assert!(!credit.sprite_enabled);
        assert!(!credit.slide);
        assert_eq!(credit.timer, 0.0);
    }
}
