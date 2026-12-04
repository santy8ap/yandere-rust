use serde::{Deserialize, Serialize};

// Ported from SchemesScript (Assembly-CSharp.dll, token 0x020004ce)
// 49 fields, 11 methods. Evidence: ev_d3b0b1cf4483e10866bfc4b327176ac66174cea535318d29be00357bec6c22e4
// Rival elimination schemes management.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchemesScript {
    pub active_scheme: i32,
    pub schemes_unlocked: Vec<bool>,
    pub scheme_costs: Vec<i32>,
    pub scheme_available: Vec<bool>,
}

impl Default for SchemesScript {
    fn default() -> Self {
        Self {
            active_scheme: 0,
            schemes_unlocked: vec![false; 10],
            scheme_costs: vec![0; 10],
            scheme_available: vec![false; 10],
        }
    }
}

impl SchemesScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Unlocks a scheme by index.
    pub fn unlock_scheme(&mut self, index: usize) {
        if index < self.schemes_unlocked.len() {
            self.schemes_unlocked[index] = true;
            self.scheme_available[index] = true;
        }
    }

    /// Sets the active scheme.
    pub fn set_active_scheme(&mut self, scheme: i32) {
        self.active_scheme = scheme;
    }

    /// Returns whether a scheme is available.
    pub fn is_scheme_available(&self, index: usize) -> bool {
        self.scheme_available.get(index).copied().unwrap_or(false)
    }

    /// Returns the currently active scheme.
    pub fn get_active_scheme(&self) -> i32 {
        self.active_scheme
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemes_default_none_unlocked() {
        let schemes = SchemesScript::new();
        assert_eq!(schemes.active_scheme, 0);
        assert!(!schemes.is_scheme_available(0));
    }

    #[test]
    fn schemes_unlock_and_activate() {
        let mut schemes = SchemesScript::new();
        schemes.unlock_scheme(0);
        assert!(schemes.is_scheme_available(0));
        schemes.set_active_scheme(0);
        assert_eq!(schemes.get_active_scheme(), 0);
    }
}