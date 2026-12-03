//! Port of `BucketContents.cs` and its subclasses `BucketWater.cs`,
//! `BucketGas.cs` and `BucketWeights.cs`.

use serde::{Deserialize, Serialize};

use crate::enums::BucketContentsType;
use crate::math::clamp01;

/// The abstract `BucketContents` interface.
pub trait BucketContents {
    fn kind(&self) -> BucketContentsType;
    fn is_cleaning_agent(&self) -> bool;
    fn is_flammable(&self) -> bool;
    fn can_be_lifted(&self, strength: i32) -> bool;
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BucketWater {
    bloodiness: f32,
    has_bleach: bool,
}

impl BucketWater {
    pub fn bloodiness(&self) -> f32 {
        self.bloodiness
    }

    pub fn set_bloodiness(&mut self, value: f32) {
        self.bloodiness = clamp01(value);
    }

    pub fn has_bleach(&self) -> bool {
        self.has_bleach
    }

    pub fn set_has_bleach(&mut self, value: bool) {
        self.has_bleach = value;
    }
}

impl BucketContents for BucketWater {
    fn kind(&self) -> BucketContentsType {
        BucketContentsType::Water
    }

    fn is_cleaning_agent(&self) -> bool {
        self.has_bleach
    }

    fn is_flammable(&self) -> bool {
        false
    }

    fn can_be_lifted(&self, _strength: i32) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BucketGas;

impl BucketContents for BucketGas {
    fn kind(&self) -> BucketContentsType {
        BucketContentsType::Gas
    }

    fn is_cleaning_agent(&self) -> bool {
        false
    }

    fn is_flammable(&self) -> bool {
        true
    }

    fn can_be_lifted(&self, _strength: i32) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BucketWeights {
    count: i32,
}

impl BucketWeights {
    pub fn count(&self) -> i32 {
        self.count
    }

    /// Negative values are stored as 0.
    pub fn set_count(&mut self, value: i32) {
        self.count = if value >= 0 { value } else { 0 };
    }
}

impl BucketContents for BucketWeights {
    fn kind(&self) -> BucketContentsType {
        BucketContentsType::Weights
    }

    fn is_cleaning_agent(&self) -> bool {
        false
    }

    fn is_flammable(&self) -> bool {
        false
    }

    fn can_be_lifted(&self, strength: i32) -> bool {
        strength > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_clamps_and_bleach_cleans() {
        let mut water = BucketWater::default();
        water.set_bloodiness(2.0);
        assert_eq!(water.bloodiness(), 1.0);
        water.set_bloodiness(-1.0);
        assert_eq!(water.bloodiness(), 0.0);
        assert!(!water.is_cleaning_agent());
        water.set_has_bleach(true);
        assert!(water.is_cleaning_agent());
    }

    #[test]
    fn weights_need_strength() {
        let mut weights = BucketWeights::default();
        weights.set_count(-3);
        assert_eq!(weights.count(), 0);
        assert!(!weights.can_be_lifted(0));
        assert!(weights.can_be_lifted(1));
        assert!(BucketGas.is_flammable());
    }
}
