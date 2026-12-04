use serde::{Deserialize, Serialize};

// Ported from RadioScript (Assembly-CSharp.dll, token 0x02000474)
// 16 fields, 6 methods. Evidence: ev_e0c13967a0be13c4fa6e8f62914ac1725e9c342524f49149f1366c0d053f13e3
// Key methods: Start, DownloadCoroutine, Update, TurnOn, TurnOff
// User strings: "Turn On", "Turn Off"

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RadioScript {
    pub student_manager: Option<()>,
    pub jukebox: Option<()>,
    pub radio_notes: Option<()>,
    pub alarm_disc: Option<()>,
    pub my_audio: Option<()>,
    pub my_renderer: Option<()>,
    pub off_texture: Option<()>,
    pub on_texture: Option<()>,
    pub victim: Option<()>,
    pub prompt: Option<()>,
    pub cooldown_timer: f32,
    pub delinquent: bool,
    pub on: bool,
    pub proximity: i32,
    pub id: i32,
    pub eighties_music: Option<()>,
}

impl Default for RadioScript {
    fn default() -> Self {
        Self {
            student_manager: None,
            jukebox: None,
            radio_notes: None,
            alarm_disc: None,
            my_audio: None,
            my_renderer: None,
            off_texture: None,
            on_texture: None,
            victim: None,
            prompt: None,
            cooldown_timer: 0.0,
            delinquent: false,
            on: false,
            proximity: 0,
            id: 0,
            eighties_music: None,
        }
    }
}

impl RadioScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ported from RadioScript.Start (token 0x06001fe3)
    /// Initializes the radio system, downloads audio, checks delinquent status.
    pub fn start(&mut self) {
        self.cooldown_timer = 0.0;
        self.on = false;
        self.proximity = 0;
    }

    /// Ported from RadioScript.DownloadCoroutine (token 0x06001fe4)
    /// Coroutine for downloading radio audio.
    pub fn download_coroutine(&mut self) {
        // Coroutine implementation - placeholder
    }

    /// Ported from RadioScript.Update (token 0x06001fe5)
    /// Main update loop: handles radio interaction, cooldown, proximity checks.
    pub fn update(&mut self, delta: f32, player_distance: f32, interact_pressed: bool) {
        if self.cooldown_timer > 0.0 {
            self.cooldown_timer = (self.cooldown_timer - delta).max(0.0);
        }

        // Update proximity based on player distance
        self.proximity = if player_distance < 2.0 { 1 } else { 0 };

        // Handle interaction
        if interact_pressed && self.cooldown_timer == 0.0 && self.proximity == 1 {
            if self.on {
                self.turn_off();
            } else {
                self.turn_on();
            }
            self.cooldown_timer = 1.0;
        }
    }

    /// Ported from RadioScript.TurnOn (token 0x06001fe6)
    /// Turns the radio on, plays audio, changes texture.
    pub fn turn_on(&mut self) {
        self.on = true;
        // Set renderer material to OnTexture
        // Play audio via MyAudio
    }

    /// Ported from RadioScript.TurnOff (token 0x06001fe7)
    /// Turns the radio off, stops audio, changes texture.
    pub fn turn_off(&mut self) {
        self.on = false;
        // Set renderer material to OffTexture
        // Stop audio via MyAudio
    }

    /// Returns whether the radio is currently on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Returns whether the radio is on cooldown.
    pub fn is_on_cooldown(&self) -> bool {
        self.cooldown_timer > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_default_off() {
        let radio = RadioScript::new();
        assert!(!radio.is_on());
        assert!(!radio.is_on_cooldown());
        assert_eq!(radio.proximity, 0);
        assert_eq!(radio.id, 0);
    }

    #[test]
    fn radio_start_initializes() {
        let mut radio = RadioScript::new();
        radio.on = true;
        radio.cooldown_timer = 5.0;
        radio.start();
        assert!(!radio.is_on());
        assert!(!radio.is_on_cooldown());
    }

    #[test]
    fn radio_turn_on_off() {
        let mut radio = RadioScript::new();
        radio.start();
        radio.turn_on();
        assert!(radio.is_on());
        radio.turn_off();
        assert!(!radio.is_on());
    }

    #[test]
    fn radio_cooldown_decreases() {
        let mut radio = RadioScript::new();
        radio.start();
        radio.cooldown_timer = 2.0;
        radio.update(1.0, 10.0, false);
        assert!((radio.cooldown_timer - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn radio_interaction_toggles() {
        let mut radio = RadioScript::new();
        radio.start();
        radio.update(0.0, 1.0, true); // Close, interact -> turn on
        assert!(radio.is_on());
        // Advance past cooldown before second interaction
        radio.cooldown_timer = 0.0;
        radio.update(0.0, 1.0, true); // Close, interact again -> turn off
        assert!(!radio.is_on());
    }

    #[test]
    fn radio_cooldown_blocks_interaction() {
        let mut radio = RadioScript::new();
        radio.start();
        radio.cooldown_timer = 2.0;
        radio.update(0.0, 1.0, true); // Should not toggle due to cooldown
        assert!(!radio.is_on());
    }
}