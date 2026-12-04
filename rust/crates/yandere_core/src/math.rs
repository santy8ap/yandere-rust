//! Minimal Unity-compatible math types used by the ported game logic.
//!
//! Unity's `Vector2`, `Vector3`, `Vector4` and `Color` are plain structs with
//! public `f32` fields.  Keeping our own types (instead of pulling in a math
//! crate) preserves the original field layout and makes the conversion to
//! Bevy/glam explicit at the rendering boundary.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// Lower-case alias used by generated/ported code (`Vector3.zero`).
    pub const fn zero() -> Self {
        Self::ZERO
    }

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Port of `Vector3.magnitude`.
    pub fn magnitude(self) -> f32 {
        self.sqr_magnitude().sqrt()
    }

    /// Port of `Vector3.sqrMagnitude`.
    pub fn sqr_magnitude(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    /// Port of `Vector3.Distance`.
    pub fn distance(a: Self, b: Self) -> f32 {
        Self::new(a.x - b.x, a.y - b.y, a.z - b.z).magnitude()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vector4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };

    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Unity `Color` stores RGBA in `f32` components.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

impl Color {
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    pub const CLEAR: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };

    /// Lower-case alias used by generated/ported code (`Color.white`).
    pub const fn white() -> Self {
        Self::WHITE
    }

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

/// Assign through NGUI's UIWidget.color with the same RGB channels. The color
/// setter compares squared RGBA distance before storing the new value.
pub(crate) fn set_widget_color_alpha(current: &mut f32, new: f32) {
    let delta = new - *current;
    if delta * delta < 1e-5_f32 * 1e-5_f32 {
        return;
    }
    *current = new;
}

/// Port of `UnityEngine.Mathf.Clamp01`.
///
/// Unity implements it as `if (value < 0) return 0; if (value > 1) return 1;
/// return value;`, so NaN passes through unchanged (as does `f32::clamp`).
pub fn clamp01(value: f32) -> f32 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

/// Port of `UnityEngine.Mathf.Lerp`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * clamp01(t)
}

/// Port of `UnityEngine.Mathf.Sign` (`f >= 0` is positive, including zero).
pub fn sign(f: f32) -> f32 {
    if f >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// Port of `UnityEngine.Mathf.MoveTowards`.
pub fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + sign(target - current) * max_delta
    }
}

/// Unity `Quaternion` (`x, y, z, w`).  `default(Quaternion)` is all zeros,
/// not the identity, so `Default` is zero as well.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Lower-case alias used by generated/ported code (`Quaternion.identity`).
    pub const fn identity() -> Self {
        Self::IDENTITY
    }

    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Unity `Plane` (`normal`, `distance`), used by the delinquent line-of-sight
/// checks.  It is a plain value type so it serializes with the rest of the
/// script state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    pub normal: Vector3,
    pub distance: f32,
}

impl Plane {
    pub const fn new(normal: Vector3, distance: f32) -> Self {
        Self { normal, distance }
    }
}
