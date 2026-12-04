//! Engine-independent port of `DoItScript` (0x020002de).
//!
//! Evidence: `decompiled/rea/do_it_script/` and its canonical REA bundle.

use serde::{Deserialize, Serialize};

use crate::math::Vector3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DoItCommand {
    SetFontSize(i32),
    SetLocalScale(Vector3),
    SetAlpha(f32),
    Destroy,
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DoItScript {
    pub MyLabel: Option<usize>,
    pub Fade: bool,
}

impl DoItScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `Start` (0x060015a7). Unity's integer maximum is exclusive.
    pub fn start<F>(&self, random_range: F) -> Vec<DoItCommand>
    where
        F: FnOnce(i32, i32) -> i32,
    {
        vec![DoItCommand::SetFontSize(random_range(50, 100))]
    }

    /// Port of `Update` (0x060015a8). Alpha is deliberately not clamped.
    pub fn update(
        &mut self,
        local_scale: Vector3,
        alpha: f32,
        delta_time: f32,
    ) -> Vec<DoItCommand> {
        let mut commands = vec![DoItCommand::SetLocalScale(Vector3::new(
            local_scale.x + delta_time,
            local_scale.y + delta_time,
            local_scale.z + delta_time,
        ))];
        if !self.Fade {
            let alpha = alpha + delta_time;
            commands.push(DoItCommand::SetAlpha(alpha));
            if alpha >= 1.0 {
                self.Fade = true;
            }
        } else {
            let alpha = alpha - delta_time;
            commands.push(DoItCommand::SetAlpha(alpha));
            if alpha <= 0.0 {
                commands.push(DoItCommand::Destroy);
            }
        }
        commands
    }
}
