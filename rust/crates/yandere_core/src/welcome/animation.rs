use crate::{math::set_widget_color_alpha, names::scene_names};

/// The welcome scene's white overlay and nine labels after scene startup.
#[derive(Clone, Debug, PartialEq)]
pub struct WelcomeAnimation {
    darkness_alpha: f32,
    label_alphas: [f32; 9],
    current_label: usize,
    speed: f32,
    continuing: bool,
}

impl Default for WelcomeAnimation {
    fn default() -> Self {
        Self {
            darkness_alpha: 1.0,
            label_alphas: [0.0; 9],
            current_label: 0,
            speed: 2.0,
            continuing: false,
        }
    }
}

impl WelcomeAnimation {
    /// Advances one frame and returns the scene to load when the exit fade reaches white.
    pub fn update(&mut self, dt: f32, any_key_down: bool) -> Option<&'static str> {
        let fade_step = dt * 2.0;
        if self.continuing {
            let alpha = self.darkness_alpha + fade_step;
            set_widget_color_alpha(&mut self.darkness_alpha, alpha);
            return (self.darkness_alpha >= 1.0).then_some(scene_names::SPONSOR_SCENE);
        }

        let alpha = self.darkness_alpha - fade_step;
        set_widget_color_alpha(&mut self.darkness_alpha, alpha);
        if self.darkness_alpha <= 0.0 {
            if any_key_down {
                self.speed += 1.0;
            }
            if let Some(label) = self.label_alphas.get_mut(self.current_label) {
                set_widget_color_alpha(label, *label + dt * self.speed);
                if *label >= 1.0 {
                    self.current_label += 1;
                }
            } else if any_key_down {
                set_widget_color_alpha(&mut self.darkness_alpha, 0.0);
                self.continuing = true;
            }
        }
        None
    }

    pub fn darkness_alpha(&self) -> f32 {
        self.darkness_alpha
    }

    pub fn label_alphas(&self) -> &[f32] {
        &self.label_alphas
    }

    /// Index of the label being revealed, or the number of labels when all are visible.
    pub fn current_label(&self) -> usize {
        self.current_label
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presses_take_effect_on_the_frame_the_overlay_clears() {
        let mut scene = WelcomeAnimation::default();
        assert_eq!(scene.darkness_alpha(), 1.0);
        assert_eq!(scene.current_label(), 0);
        assert_eq!(scene.label_alphas(), &[0.0; 9]);

        assert_eq!(scene.update(0.25, true), None);
        assert_eq!(scene.darkness_alpha(), 0.5);
        assert_eq!(scene.speed(), 2.0);
        assert_eq!(scene.label_alphas(), &[0.0; 9]);

        assert_eq!(scene.update(0.25, true), None);
        assert_eq!(scene.darkness_alpha(), 0.0);
        assert_eq!(scene.speed(), 3.0);
        assert_eq!(scene.label_alphas()[0], 0.75);
        assert_eq!(scene.current_label(), 0);
    }

    #[test]
    fn overshoot_stays_on_each_label_and_the_last_press_only_reveals_it() {
        let mut scene = WelcomeAnimation::default();
        for index in 0..9 {
            let pressed = index == 8;
            assert_eq!(scene.update(1.0, pressed), None);
            assert_eq!(scene.current_label(), index + 1);
            assert_eq!(scene.label_alphas()[index], if pressed { 3.0 } else { 2.0 });
            assert!(scene.label_alphas()[index + 1..].iter().all(|&a| a == 0.0));
        }
        assert_eq!(scene.darkness_alpha(), -17.0);
        assert_eq!(scene.update(1.0, false), None);
        assert_eq!(scene.darkness_alpha(), -19.0);
        assert_eq!(scene.update(1.0, true), None);
        assert_eq!(scene.darkness_alpha(), 0.0);
        assert_eq!(scene.speed(), 4.0);
        assert_eq!(scene.update(0.0, true), None);
        assert_eq!(scene.darkness_alpha(), 0.0);
        assert_eq!(scene.speed(), 4.0);
        assert_eq!(scene.update(0.25, false), None);
        assert_eq!(scene.update(0.5, false), Some(scene_names::SPONSOR_SCENE));
        assert_eq!(scene.darkness_alpha(), 1.5);
    }

    #[test]
    fn tiny_frame_steps_do_not_accumulate_and_paused_presses_still_accelerate() {
        let mut scene = WelcomeAnimation::default();
        for _ in 0..16 {
            scene.update(0.000001, false);
        }
        assert_eq!(scene.darkness_alpha(), 1.0);
        scene.update(0.5, false);
        assert_eq!(scene.current_label(), 1);
        for _ in 0..16 {
            scene.update(0.000001, false);
        }
        assert_eq!(scene.darkness_alpha(), 0.0);
        assert_eq!(scene.label_alphas()[1], 0.0);
        scene.update(0.0, true);
        assert_eq!(scene.speed(), 3.0);
        assert_eq!(scene.label_alphas()[1], 0.0);
    }

    #[test]
    fn widget_writes_at_the_comparison_boundary_and_propagates_nan() {
        let mut alpha = 0.0;
        set_widget_color_alpha(&mut alpha, 1e-5);
        assert_eq!(alpha, 1e-5);

        let mut scene = WelcomeAnimation::default();
        scene.update(f32::NAN, true);
        assert!(scene.darkness_alpha().is_nan());
        assert_eq!(scene.speed(), 2.0);
        assert_eq!(scene.label_alphas(), &[0.0; 9]);
    }
}
