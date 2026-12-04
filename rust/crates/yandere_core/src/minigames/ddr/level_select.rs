//! Level selection and horizontal icon movement for the dance machine.

use crate::math::clamp01;

/// The axis is sampled continuously. Each button is true on its press frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectInput {
    pub confirm_axis: f32,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub cancel: bool,
}

/// The caller handles a level request first, then an exit request if both occur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectActions {
    pub load_level: Option<usize>,
    pub boot_out: bool,
}

#[derive(Debug, Default)]
enum Phase {
    #[default]
    Closed,
    WaitingForRelease,
    Navigating,
}

#[derive(Debug, Default)]
pub struct LevelSelector {
    phase: Phase,
    cursor: usize,
    positions: Vec<f32>,
}

fn icon_x(index: usize, cursor: usize) -> f32 {
    (index as i32).wrapping_sub(cursor as i32).wrapping_mul(400) as f32
}

impl LevelSelector {
    /// Lay out the current catalog with the remembered selection centered.
    pub fn open(&mut self, level_count: usize) {
        if let Some(last) = level_count.checked_sub(1) {
            self.cursor = self.cursor.min(last);
        }
        self.positions = (0..level_count).map(|i| icon_x(i, self.cursor)).collect();
        self.phase = Phase::WaitingForRelease;
    }

    pub fn close(&mut self) {
        self.positions.clear();
        self.phase = Phase::Closed;
    }

    pub fn selected_index(&self) -> Option<usize> {
        (!self.positions.is_empty()).then_some(self.cursor)
    }

    pub fn icon_positions(&self) -> &[f32] {
        &self.positions
    }

    /// Begin updates after the caller's opening fade and end-of-frame wait.
    /// The first neutral axis sample enables navigation on that same frame.
    /// The caller handles playback, exit, and closing the selector.
    pub fn update(
        &mut self,
        input: SelectInput,
        manager_time: f32,
        delta_time: f32,
    ) -> SelectActions {
        match self.phase {
            Phase::Closed => return SelectActions::default(),
            Phase::WaitingForRelease if input.confirm_axis != 0.0 => {
                return SelectActions::default();
            }
            Phase::WaitingForRelease => self.phase = Phase::Navigating,
            Phase::Navigating => {}
        }

        if let Some(last) = self.positions.len().checked_sub(1) {
            let step = if input.left {
                -1.0
            } else if input.right {
                1.0
            } else {
                0.0
            };
            let scroll = (self.cursor as f32 + step).clamp(0.0, last as f32);
            self.cursor = (scroll.round_ties_even() as usize).min(last);
        }
        let t = clamp01(10.0 * delta_time);
        for (index, x) in self.positions.iter_mut().enumerate() {
            *x += (icon_x(index, self.cursor) - *x) * t;
        }

        SelectActions {
            load_level: self.selected_index().filter(|_| input.confirm),
            boot_out: input.cancel && manager_time > 2.0,
        }
    }
}
