//! SponsorSetScript's logo assignment and positions in panel-local space.

use crate::math::Vector3;

/// Source assets and current UI state for one physical slot in the panel.
pub struct SponsorSlot<'a, Image: ?Sized> {
    pub logo: Option<&'a Image>,
    pub name: Option<&'a str>,
    pub active: bool,
    pub texture: Option<&'a Image>,
    pub label: &'a str,
    pub local_position: Vector3,
}

impl<Image: ?Sized> Default for SponsorSlot<'_, Image> {
    fn default() -> Self {
        Self {
            logo: None,
            name: None,
            active: false,
            texture: None,
            label: "",
            local_position: Vector3::ZERO,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SponsorLayout {
    pub distance: f32,
    pub height: f32,
    pub parent_position: Vector3,
}

impl Default for SponsorLayout {
    fn default() -> Self {
        Self {
            distance: 325.0,
            height: 375.0,
            parent_position: Vector3::new(0.0, 0.0, 1.0),
        }
    }
}

impl SponsorLayout {
    /// Populate slots 1 onward. Slot 0 is reserved. Position assignments use
    /// physical indices even when there are gaps between the supplied logos.
    pub fn apply<Image: ?Sized>(&mut self, slots: &mut [SponsorSlot<'_, Image>]) -> usize {
        let mut count = 0;
        for slot in slots.iter_mut().skip(1) {
            slot.active = slot.logo.is_some();
            if let Some(logo) = slot.logo {
                slot.texture = Some(logo);
                slot.label = slot.name.unwrap_or_default();
                count += 1;
            }
        }
        if count < 5 {
            self.height = 0.0;
        } else {
            self.parent_position = Vector3::new(0.0, 0.05, 1.0);
        }
        let first: &[i8] = match count {
            0 => &[],
            1 => &[0],
            2 => &[-1, 1],
            // The three-logo layout places the first and third at the same X.
            3 => &[2, 0, 2],
            _ => &[-3, -1, 1, 3],
        };
        let second: &[i8] = match count {
            5 => &[0],
            6 => &[-1, 1],
            7 => &[-2, 0, 2],
            8 => &[-3, -1, 1, 3],
            _ => &[],
        };
        for (start, row, y) in [(1, first, self.height), (5, second, -self.height)] {
            for (slot, &factor) in slots.iter_mut().skip(start).zip(row) {
                let x = if factor == 0 {
                    0.0
                } else {
                    self.distance * f32::from(factor)
                };
                slot.local_position = Vector3::new(x, y, 0.0);
            }
        }
        count
    }
}
