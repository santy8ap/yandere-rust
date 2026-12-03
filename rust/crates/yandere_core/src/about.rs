//! Engine-independent port of `AboutScript.cs`.
//!
//! The original is a Unity `MonoBehaviour` that animates a row of labels:
//! each press of `Xbox_A` slides one more label in from the right, and once
//! every label has been requested the whole row slides out to the left while
//! the link label and the two Yuno textures fade in.
//!
//! `Time.deltaTime` is passed explicitly so the state machine can be tested
//! without an engine.  The Unity `Transform` / `UILabel` / `UITexture` objects
//! are reduced to their animated properties; the Bevy layer renders them.

use serde::{Deserialize, Serialize};

use crate::math::{lerp, Vector3};

/// One label from `AboutScript.Labels`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AboutLabel {
    /// `Transform.localPosition`.
    pub local_position: Vector3,
    /// `SlideIn[ID]`: the label is moving towards `x = 0`.
    pub slide_in: bool,
    /// `SlideOut[ID]`: the label is moving off-screen to the left.
    pub slide_out: bool,
}

impl Default for AboutLabel {
    fn default() -> Self {
        // `Start` only changes `localPosition.x`; the scene supplies y/z.
        Self {
            local_position: Vector3::new(2000.0, 0.0, 0.0),
            slide_in: false,
            slide_out: false,
        }
    }
}

/// Port of the fields and `Update` state machine of `AboutScript`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AboutScreen {
    /// `Labels`.
    pub labels: Vec<AboutLabel>,
    /// `LinkLabel.color.a`.
    pub link_label_alpha: f32,
    /// `Yuno1.color.a`.
    pub yuno1_alpha: f32,
    /// `Yuno2.color.a`.
    pub yuno2_alpha: f32,
    /// `Yuno2.transform.localScale`.
    pub yuno2_scale: Vector3,
    /// `SlideID`.
    pub slide_id: i32,
    /// `ID`: the original reuses this field as the loop variable.
    pub id: i32,
    /// `Timer`.
    pub timer: f32,
}

impl AboutScreen {
    /// Create a screen with `num_labels` labels, like the scene array.
    pub fn new(num_labels: usize) -> Self {
        Self {
            labels: vec![AboutLabel::default(); num_labels],
            ..Self::default()
        }
    }

    /// `AboutScript.Start`: move every label off-screen to the right.
    ///
    /// The original only writes `x`; y and z keep their scene values.  We
    /// reset the animation flags as well so the screen can be restarted.
    pub fn start(&mut self) {
        for label in &mut self.labels {
            label.local_position.x = 2000.0;
            label.slide_in = false;
            label.slide_out = false;
        }
        self.slide_id = 0;
        self.id = 0;
        self.timer = 0.0;
        self.link_label_alpha = 0.0;
        self.yuno1_alpha = 0.0;
        self.yuno2_alpha = 0.0;
        self.yuno2_scale = Vector3::ZERO;
    }

    /// `Input.GetButtonDown(InputNames.Xbox_A)` branch.
    pub fn press_a(&mut self) {
        if self.slide_id >= 0 && (self.slide_id as usize) < self.labels.len() {
            self.labels[self.slide_id as usize].slide_in = true;
        }
        self.slide_id += 1;
    }

    /// `AboutScript.Update`, with `Time.deltaTime` supplied by the caller.
    pub fn update(&mut self, delta_time: f32) {
        let label_count = self.labels.len() as i32;

        // While the labels are still sliding in, the original returns early:
        // Timer and the link/Yuno animations do not advance yet.
        if self.slide_id < label_count + 1 {
            for label in &mut self.labels {
                if label.slide_in {
                    label.local_position.x = lerp(label.local_position.x, 0.0, delta_time);
                }
            }
            return;
        }

        self.timer += delta_time * 10.0;

        for (index, label) in self.labels.iter_mut().enumerate() {
            if self.timer > index as f32 {
                label.slide_out = true;
                if label.local_position.x > 0.0 {
                    label.local_position.x = -0.1;
                }
            }
        }

        for label in &mut self.labels {
            if label.slide_out {
                // The original is frame-rate dependent here: it does not use
                // Time.deltaTime, it simply moves the label 1% per frame.
                label.local_position.x += label.local_position.x * 0.01;
            }
        }

        if self.slide_id > label_count + 1 {
            self.link_label_alpha += delta_time;
        }
        if self.slide_id > label_count + 2 {
            self.yuno1_alpha += delta_time;
        }
        if self.slide_id > label_count + 3 {
            self.yuno2_alpha += delta_time;
            self.yuno2_scale.x += delta_time * 0.1;
            self.yuno2_scale.y += delta_time * 0.1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen_with_slides_in(count: usize, presses: usize) -> AboutScreen {
        let mut screen = AboutScreen::new(count);
        screen.start();
        for _ in 0..presses {
            screen.press_a();
        }
        screen
    }

    #[test]
    fn start_moves_labels_off_screen_and_resets_the_animation() {
        let mut screen = AboutScreen::new(3);
        screen.press_a();
        screen.update(0.5);
        screen.link_label_alpha = 1.0;
        screen.yuno2_scale = Vector3::new(2.0, 2.0, 1.0);

        screen.start();

        assert_eq!(screen.slide_id, 0);
        assert_eq!(screen.id, 0);
        assert_eq!(screen.timer, 0.0);
        assert_eq!(screen.link_label_alpha, 0.0);
        assert_eq!(screen.yuno2_scale, Vector3::ZERO);
        for label in &screen.labels {
            assert_eq!(label.local_position.x, 2000.0);
            assert!(!label.slide_in);
            assert!(!label.slide_out);
        }
    }

    #[test]
    fn each_press_reveals_one_label_and_extra_presses_are_ignored() {
        let mut screen = screen_with_slides_in(2, 1);
        assert_eq!(screen.slide_id, 1);
        assert!(screen.labels[0].slide_in);
        assert!(!screen.labels[1].slide_in);

        screen.press_a();
        assert_eq!(screen.slide_id, 2);
        assert!(screen.labels[1].slide_in);

        // `SlideID < Labels.Length` is false now, so nothing else is marked.
        screen.press_a();
        screen.press_a();
        assert_eq!(screen.slide_id, 4);
        assert!(screen.labels[0].slide_in);
        assert!(screen.labels[1].slide_in);
    }

    #[test]
    fn labels_slide_in_while_the_timer_is_frozen() {
        let mut screen = screen_with_slides_in(3, 1);

        screen.update(0.5);
        assert_eq!(screen.labels[0].local_position.x, 1000.0);
        assert_eq!(screen.timer, 0.0);

        // `Mathf.Lerp` clamps t to 1, so a long frame snaps to the target.
        screen.update(2.0);
        assert_eq!(screen.labels[0].local_position.x, 0.0);
        assert_eq!(screen.timer, 0.0);
        assert_eq!(screen.link_label_alpha, 0.0);
    }

    #[test]
    fn timer_starts_only_after_every_label_has_been_requested() {
        let mut screen = screen_with_slides_in(2, 2);
        screen.update(1.0);
        assert_eq!(screen.timer, 0.0);

        screen.press_a();
        screen.update(0.05);
        assert_eq!(screen.timer, 0.5);

        // Timer 0.5 > ID 0, but not > ID 1.
        assert!(screen.labels[0].slide_out);
        assert!(!screen.labels[1].slide_out);
        // Both labels finished sliding in (x = 0), and the original only
        // moves a label to -0.1 when its x is still positive.  A label that
        // reached x = 0 therefore stays at 0.
        assert_eq!(screen.labels[0].local_position.x, 0.0);
    }

    #[test]
    fn slide_out_moves_labels_that_have_not_finished_sliding_in() {
        // Press three times without updating: labels 0 and 1 are marked
        // SlideIn, but their x is still 2000 when the timer starts.
        let mut screen = screen_with_slides_in(2, 3);
        screen.update(0.05);
        assert_eq!(screen.timer, 0.5);

        assert!(screen.labels[0].slide_out);
        assert!(!screen.labels[1].slide_out);
        // The original sets x to -0.1 and then applies its 1% shift.
        assert!((screen.labels[0].local_position.x - (-0.101)).abs() < 1e-6);
        assert_eq!(screen.labels[1].local_position.x, 2000.0);
    }

    #[test]
    fn link_and_yuno_animations_start_at_their_own_slide_ids() {
        let mut screen = screen_with_slides_in(2, 4);
        assert_eq!(screen.slide_id, 4);

        // SlideID > Labels.Length + 1 (3): link starts.
        screen.update(0.1);
        assert!((screen.link_label_alpha - 0.1).abs() < 1e-6);
        assert_eq!(screen.yuno1_alpha, 0.0);
        assert_eq!(screen.yuno2_alpha, 0.0);

        // SlideID > Labels.Length + 2 (4): Yuno1 starts.
        screen.press_a();
        screen.update(0.1);
        assert!((screen.link_label_alpha - 0.2).abs() < 1e-6);
        assert!((screen.yuno1_alpha - 0.1).abs() < 1e-6);
        assert_eq!(screen.yuno2_alpha, 0.0);

        // SlideID > Labels.Length + 3 (5): Yuno2 starts and grows.
        screen.press_a();
        screen.update(0.1);
        assert!((screen.yuno2_alpha - 0.1).abs() < 1e-6);
        assert!((screen.yuno2_scale.x - 0.01).abs() < 1e-6);
        assert!((screen.yuno2_scale.y - 0.01).abs() < 1e-6);
        assert_eq!(screen.yuno2_scale.z, 0.0);
    }

    #[test]
    fn an_empty_screen_does_not_panic() {
        let mut screen = AboutScreen::new(0);
        screen.start();
        screen.press_a();
        screen.press_a();
        screen.update(1.0);
        assert_eq!(screen.slide_id, 2);
        assert!(screen.link_label_alpha > 0.0);
    }
}
