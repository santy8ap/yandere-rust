//! Navigation and icon examination on the title checklist.

use crate::math::{lerp, Vector3};

const COLUMNS: usize = 8;
const VISIBLE_ROWS: usize = 3;
const MAX_OFFSET: usize = 3;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GridInput {
    pub up: bool,
    pub down: bool,
    pub right: bool,
    pub left: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ChecklistGrid {
    row: usize,
    column: usize,
    offset: usize,
}

impl ChecklistGrid {
    pub fn navigate(&mut self, input: GridInput) {
        if input.up {
            if self.row > 0 {
                self.row -= 1;
            } else {
                self.offset = self.offset.saturating_sub(1);
            }
        }
        if input.down {
            if self.row + 1 < VISIBLE_ROWS {
                self.row += 1;
            } else {
                self.offset = (self.offset + 1).min(MAX_OFFSET);
            }
        }
        if input.right {
            self.column = (self.column + 1) % COLUMNS;
        }
        if input.left {
            self.column = (self.column + COLUMNS - 1) % COLUMNS;
        }
    }

    /// Checklist slot, numbered from 1 through 48.
    pub fn selected_slot(&self) -> usize {
        1 + (self.offset + self.row) * COLUMNS + self.column
    }

    pub fn highlight(&self, z: f32) -> Vector3 {
        Vector3::new(
            -350.0 + 100.0 * self.column as f32,
            100.0 - 100.0 * self.row as f32,
            z,
        )
    }

    pub fn scroll_position(&self, current: Vector3, dt: f32) -> Vector3 {
        let target = Vector3::new(0.0, 100.0 * self.offset as f32, 0.0);
        lerp_vector(current, target, 10.0 * dt)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconTransform {
    pub position: Vector3,
    pub scale: Vector3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconParent {
    Examined,
    Icons,
}

impl IconParent {
    pub fn depth(self) -> i32 {
        match self {
            Self::Examined => 2,
            Self::Icons => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomUpdate {
    /// Apply these values in the current parent's local space.
    pub transform: IconTransform,
    /// Then reparent while preserving the world transform, and set the icon depth.
    pub reparent: Option<IconParent>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ChecklistZoom {
    #[default]
    Idle,
    Zoomed {
        original_position: Vector3,
    },
    Shrinking {
        original_position: Vector3,
    },
}

const EXAMINED_SCALE: Vector3 = Vector3::new(0.6, 0.6, 0.6);
const ICON_SCALE: Vector3 = Vector3::new(0.195, 0.195, 0.195);

impl ChecklistZoom {
    /// Call once per frame with the icon's local transform under its current parent.
    pub fn update(
        &mut self,
        current: IconTransform,
        examine: bool,
        back: bool,
        dt: f32,
    ) -> ZoomUpdate {
        let mut result = ZoomUpdate {
            transform: current,
            reparent: None,
        };
        let t = 10.0 * dt;
        match *self {
            Self::Idle => {
                if examine {
                    *self = Self::Zoomed {
                        original_position: current.position,
                    };
                    result.reparent = Some(IconParent::Examined);
                }
            }
            Self::Zoomed { original_position } => {
                result.transform.position = lerp_vector(current.position, Vector3::ZERO, t);
                result.transform.scale = lerp_vector(current.scale, EXAMINED_SCALE, t);
                if back {
                    *self = Self::Shrinking { original_position };
                    result.reparent = Some(IconParent::Icons);
                }
            }
            Self::Shrinking { original_position } => {
                result.transform.position = lerp_vector(current.position, original_position, t);
                result.transform.scale = lerp_vector(current.scale, ICON_SCALE, t);
                if result.transform.scale.x < 0.2 {
                    result.transform.position = original_position;
                    result.transform.scale = ICON_SCALE;
                    *self = Self::Idle;
                }
            }
        }
        result
    }
}

fn lerp_vector(current: Vector3, target: Vector3, t: f32) -> Vector3 {
    Vector3::new(
        lerp(current.x, target.x, t),
        lerp(current.y, target.y, t),
        lerp(current.z, target.z, t),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_directions_at_the_top_edge_apply_up_before_down() {
        let mut grid = ChecklistGrid::default();
        assert_eq!(grid.selected_slot(), 1);
        grid.navigate(GridInput {
            up: true,
            down: true,
            right: true,
            left: true,
        });
        assert_eq!(grid.selected_slot(), 9);
        assert_eq!(grid.highlight(5.0), Vector3::new(-350.0, 0.0, 5.0));
    }

    #[test]
    fn scrolling_stops_at_both_ends_and_columns_wrap_within_the_row() {
        let mut grid = ChecklistGrid::default();
        grid.navigate(GridInput {
            left: true,
            ..GridInput::default()
        });
        for slot in [16, 24, 32, 40, 48, 48] {
            grid.navigate(GridInput {
                down: true,
                ..GridInput::default()
            });
            assert_eq!(grid.selected_slot(), slot);
        }
        assert_eq!(grid.highlight(-3.0), Vector3::new(350.0, -100.0, -3.0));
        let position = Vector3::new(4.0, 20.0, -8.0);
        assert_eq!(grid.scroll_position(position, -0.25), position);
        assert_eq!(
            grid.scroll_position(position, 0.05),
            Vector3::new(2.0, 160.0, -4.0)
        );
        assert_eq!(
            grid.scroll_position(position, 0.25),
            Vector3::new(0.0, 300.0, 0.0)
        );
        grid.navigate(GridInput {
            right: true,
            ..GridInput::default()
        });
        for slot in [33, 25, 17, 9, 1, 1] {
            grid.navigate(GridInput {
                up: true,
                ..GridInput::default()
            });
            assert_eq!(grid.selected_slot(), slot);
        }
    }

    #[test]
    fn zoom_updates_before_reparenting_and_snaps_only_below_the_threshold() {
        let mut zoom = ChecklistZoom::default();
        let original = IconTransform {
            position: Vector3::new(-350.0, 100.0, 4.0),
            scale: ICON_SCALE,
        };
        let opened = zoom.update(original, true, true, 0.1);
        assert_eq!(opened.transform, original);
        assert_eq!(opened.reparent, Some(IconParent::Examined));
        assert_eq!(IconParent::Examined.depth(), 2);

        // The host supplies the new local transform after preserving the world transform.
        let examined = IconTransform {
            position: Vector3::new(30.0, -20.0, 6.0),
            scale: Vector3::new(0.4, 0.4, 0.4),
        };
        let closing = zoom.update(examined, false, true, 0.05);
        assert_eq!(closing.transform.position, Vector3::new(15.0, -10.0, 3.0));
        assert_eq!(closing.transform.scale, Vector3::new(0.5, 0.5, 0.5));
        assert_eq!(closing.reparent, Some(IconParent::Icons));
        assert_eq!(IconParent::Icons.depth(), 0);

        let threshold = IconTransform {
            position: Vector3::new(8.0, 10.0, 12.0),
            scale: Vector3::new(0.2, 0.5, 0.8),
        };
        let pending = zoom.update(threshold, false, false, 0.0);
        assert_eq!(pending.transform, threshold);
        assert_eq!(pending.reparent, None);
        assert!(matches!(zoom, ChecklistZoom::Shrinking { .. }));
        let finished = zoom.update(pending.transform, false, false, 0.01);
        assert_eq!(finished.transform, original);
        assert_eq!(finished.reparent, None);
        assert_eq!(zoom, ChecklistZoom::Idle);
    }
}
