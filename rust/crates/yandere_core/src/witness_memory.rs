//! Port of `WitnessMemory.cs`.

use serde::{Deserialize, Serialize};

use crate::enums::WitnessMemoryType;

/// `Enum.GetValues(typeof(WitnessMemoryType)).Length`.
pub const MEMORY_TYPE_COUNT: usize = 5;

pub const LONG_MEMORY_SPAN: f32 = 28_800.0;
pub const MEDIUM_MEMORY_SPAN: f32 = 7_200.0;
pub const SHORT_MEMORY_SPAN: f32 = 1_800.0;
pub const VERY_SHORT_MEMORY_SPAN: f32 = 120.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WitnessMemory {
    /// Seconds since each memory type was last refreshed.
    memories: [f32; MEMORY_TYPE_COUNT],
    memory_span: f32,
}

impl Default for WitnessMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl WitnessMemory {
    pub fn new() -> Self {
        Self {
            memories: [f32::INFINITY; MEMORY_TYPE_COUNT],
            // The original always uses the short span.
            memory_span: SHORT_MEMORY_SPAN,
        }
    }

    pub fn remembers(&self, kind: WitnessMemoryType) -> bool {
        self.memories[kind as usize] < self.memory_span
    }

    pub fn refresh(&mut self, kind: WitnessMemoryType) {
        self.memories[kind as usize] = 0.0;
    }

    pub fn tick(&mut self, dt: f32) {
        for memory in &mut self.memories {
            *memory += dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgets_after_short_span() {
        let mut memory = WitnessMemory::new();
        assert!(!memory.remembers(WitnessMemoryType::Corpse));
        memory.refresh(WitnessMemoryType::Corpse);
        assert!(memory.remembers(WitnessMemoryType::Corpse));
        memory.tick(SHORT_MEMORY_SPAN - 1.0);
        assert!(memory.remembers(WitnessMemoryType::Corpse));
        memory.tick(1.0);
        assert!(!memory.remembers(WitnessMemoryType::Corpse));
        assert!(!memory.remembers(WitnessMemoryType::Weapon));
    }

    #[test]
    fn count_matches_enum() {
        assert_eq!(WitnessMemoryType::Weapon as usize + 1, MEMORY_TYPE_COUNT);
    }
}
