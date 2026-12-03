//! Engine-independent port of `ModernTaskPromptScript.cs`.
//!
//! The modern (non-1980s) task prompt is the small American-flag pickup that
//! unlocks Seiyo's task.  Touching it changes the flag texture, grants the
//! flag and permanently disables the prompt.

use serde::{Deserialize, Serialize};

/// Mutations produced by one `ModernTaskPromptScript.Update`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModernTaskPromptTick {
    /// `ChangeFlag()`: swap the renderer's material texture.
    pub change_flag: bool,
    /// `Yandere.Inventory.AmericanFlag = true`.
    pub american_flag: bool,
    pub removed: bool,
    /// `Prompt.enabled`.
    pub prompt_enabled: Option<bool>,
    /// `Prompt.Hide()`.
    pub hide_prompt: bool,
    /// The script's own `enabled` flag.
    pub component_enabled: bool,
}

/// Port of `ModernTaskPromptScript`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModernTaskPrompt {
    pub removed: bool,
    pub prompt_enabled: bool,
    pub component_enabled: bool,
}

impl Default for ModernTaskPrompt {
    fn default() -> Self {
        Self {
            removed: false,
            prompt_enabled: true,
            component_enabled: true,
        }
    }
}

impl ModernTaskPrompt {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ModernTaskPromptScript.Update`.
    pub fn update(&mut self, circle0_fill: f32) -> ModernTaskPromptTick {
        if !self.component_enabled || self.removed || circle0_fill != 0.0 {
            return ModernTaskPromptTick::default();
        }

        self.removed = true;
        self.prompt_enabled = false;
        self.component_enabled = false;

        ModernTaskPromptTick {
            change_flag: true,
            american_flag: true,
            removed: true,
            prompt_enabled: Some(false),
            hide_prompt: true,
            component_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touching_the_prompt_acquires_the_flag_and_disables_it() {
        let mut prompt = ModernTaskPrompt::new();

        let tick = prompt.update(0.0);

        assert!(tick.change_flag);
        assert!(tick.american_flag);
        assert!(tick.removed);
        assert_eq!(tick.prompt_enabled, Some(false));
        assert!(tick.hide_prompt);
        assert!(!tick.component_enabled);
        assert!(prompt.removed);
        assert!(!prompt.prompt_enabled);
        assert!(!prompt.component_enabled);
    }

    #[test]
    fn partial_fill_does_nothing() {
        let mut prompt = ModernTaskPrompt::new();

        let tick = prompt.update(0.5);

        assert_eq!(tick, ModernTaskPromptTick::default());
        assert!(!prompt.removed);
        assert!(prompt.prompt_enabled);
        assert!(prompt.component_enabled);
    }

    #[test]
    fn a_removed_prompt_never_fires_again() {
        let mut prompt = ModernTaskPrompt::new();
        prompt.update(0.0);

        let tick = prompt.update(0.0);

        assert_eq!(tick, ModernTaskPromptTick::default());
    }
}
