//! Mutable gamepad part of `InputNames.cs` plus the switching logic of
//! `GamepadSwitcherScript.cs`.
//!
//! In C# the sixteen `InputNames.Xbox_*` fields are `public static string`
//! and `GamepadSwitcherScript` overwrites them at runtime with Sony, Xbox or
//! Android axis/button names.  Their initial values (the type initializer)
//! live in [`crate::names::input_names`]; the current values live here.
//!
//! Note the original quirk: the initial `Xbox_Back` is `"Back"`, but
//! `UseXboxInputs` sets it to `"Select"`.
//!
//! The Unity-only parts of the script (singleton `DontDestroyOnLoad`, reading
//! `Input.GetJoystickNames()` / `Gamepad.current`) are left to the caller,
//! which passes those values into [`GamepadSwitcher::start`] and
//! [`GamepadSwitcher::update`].

use std::sync::RwLock;

use crate::names::input_names as initial;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GamepadInputNames {
    pub joy_x: &'static str,
    pub joy_y: &'static str,
    pub a: &'static str,
    pub b: &'static str,
    pub x: &'static str,
    pub y: &'static str,
    pub lb: &'static str,
    pub rb: &'static str,
    pub start: &'static str,
    pub back: &'static str,
    pub ls: &'static str,
    pub rs: &'static str,
    pub lt: &'static str,
    pub rt: &'static str,
    pub dpad_x: &'static str,
    pub dpad_y: &'static str,
}

impl GamepadInputNames {
    /// Values assigned by the `InputNames` type initializer.
    pub const INITIAL: Self = Self {
        joy_x: initial::XBOX_JOY_X,
        joy_y: initial::XBOX_JOY_Y,
        a: initial::XBOX_A,
        b: initial::XBOX_B,
        x: initial::XBOX_X,
        y: initial::XBOX_Y,
        lb: initial::XBOX_LB,
        rb: initial::XBOX_RB,
        start: initial::XBOX_START,
        back: initial::XBOX_BACK,
        ls: initial::XBOX_LS,
        rs: initial::XBOX_RS,
        lt: initial::XBOX_LT,
        rt: initial::XBOX_RT,
        dpad_x: initial::XBOX_DPAD_X,
        dpad_y: initial::XBOX_DPAD_Y,
    };

    /// `UseSonyInputs`.
    pub const SONY: Self = Self {
        joy_x: "Sony Joystick X",
        joy_y: "Sony Joystick Y",
        a: "Sony A",
        b: "Sony B",
        x: "Sony X",
        y: "Sony Y",
        lb: "Sony LB",
        rb: "Sony RB",
        start: "Sony Start",
        back: "Sony Select",
        ls: "Sony LS",
        rs: "Sony RS",
        lt: "Sony LT",
        rt: "Sony RT",
        dpad_x: "Sony DpadX",
        dpad_y: "Sony DpadY",
    };

    /// `UseXboxInputs`.
    pub const XBOX: Self = Self {
        joy_x: "Joystick X",
        joy_y: "Joystick Y",
        a: "A",
        b: "B",
        x: "X",
        y: "Y",
        lb: "LB",
        rb: "RB",
        start: "Start",
        back: "Select",
        ls: "LS",
        rs: "RS",
        lt: "LT",
        rt: "RT",
        dpad_x: "DpadX",
        dpad_y: "DpadY",
    };

    /// `UseAndroidInputs` (never called in the shipped build).
    pub const ANDROID: Self = Self {
        joy_x: "Android RStickX",
        joy_y: "Android RStickY",
        a: "A",
        b: "B",
        x: "X",
        y: "Y",
        lb: "LB",
        rb: "RB",
        start: "Button 10",
        back: "Button 11",
        ls: "LS",
        rs: "RS",
        lt: "Axis 13",
        rt: "Axis 12",
        dpad_x: "Android DpadX",
        dpad_y: "Android DpadY",
    };
}

static CURRENT: RwLock<GamepadInputNames> = RwLock::new(GamepadInputNames::INITIAL);

/// Current value of the `InputNames.Xbox_*` statics.
pub fn current() -> GamepadInputNames {
    *CURRENT.read().expect("input names lock")
}

fn set(names: GamepadInputNames) {
    *CURRENT.write().expect("input names lock") = names;
}

pub fn use_sony_inputs() {
    set(GamepadInputNames::SONY);
}

pub fn use_xbox_inputs() {
    set(GamepadInputNames::XBOX);
}

pub fn use_android_inputs() {
    set(GamepadInputNames::ANDROID);
}

/// Restore the type-initializer values (process start).
pub fn reset() {
    set(GamepadInputNames::INITIAL);
}

/// `CheckForSonyController`: every controller is examined in order, so the
/// last matching name wins.
pub fn check_for_sony_controller<S: AsRef<str>>(current_controllers: &[S]) {
    for controller in current_controllers {
        let lower = controller.as_ref().to_lowercase();
        if lower.contains("xbox") || lower.contains('8') || lower.contains("ult") {
            use_xbox_inputs();
        } else if lower.contains("dual") || lower.contains("less") {
            use_sony_inputs();
        }
    }
}

/// What the script reads from `Gamepad.current`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GamepadInfo {
    /// Stand-in for `Gamepad.current.GetType()`.
    pub type_name: String,
    /// `Gamepad.current is DualShockGamepad`.
    pub is_dual_shock: bool,
}

/// Per-instance state of `GamepadSwitcherScript`.
#[derive(Clone, Debug, Default)]
pub struct GamepadSwitcher {
    pub last_gamepad_type: Option<String>,
    last_controllers: Vec<String>,
}

impl GamepadSwitcher {
    fn apply(gamepad: &GamepadInfo) {
        if gamepad.is_dual_shock {
            use_sony_inputs();
        } else {
            use_xbox_inputs();
        }
    }

    /// `Start` (after the singleton check).  Unlike `Update`, it does not
    /// record `LastGamepadType` or `lastControllers`.
    pub fn start(&mut self, joystick_names: &[String], gamepad: Option<&GamepadInfo>) {
        check_for_sony_controller(joystick_names);
        if let Some(gamepad) = gamepad {
            Self::apply(gamepad);
        }
    }

    /// `Update`.
    pub fn update(&mut self, joystick_names: Vec<String>, gamepad: Option<&GamepadInfo>) {
        if let Some(gamepad) = gamepad {
            if self.last_gamepad_type.as_deref() != Some(gamepad.type_name.as_str()) {
                Self::apply(gamepad);
                self.last_gamepad_type = Some(gamepad.type_name.clone());
            }
        }
        let last = &self.last_controllers;
        let changed = joystick_names.len() != last.len()
            || (!joystick_names.is_empty() && !last.is_empty() && joystick_names[0] != last[0])
            || (joystick_names.len() > 1 && last.len() > 1 && joystick_names[1] != last[1]);
        if changed {
            check_for_sony_controller(&joystick_names);
        }
        self.last_controllers = joystick_names;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // The names are process-global, like the C# statics.
    static LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn initial_back_differs_from_xbox_profile() {
        assert_eq!(GamepadInputNames::INITIAL.back, "Back");
        assert_eq!(GamepadInputNames::XBOX.back, "Select");
        let mut xbox = GamepadInputNames::XBOX;
        xbox.back = "Back";
        assert_eq!(xbox, GamepadInputNames::INITIAL);
    }

    #[test]
    fn controller_name_detection_last_match_wins() {
        let _guard = LOCK.lock().unwrap();
        reset();
        check_for_sony_controller(&["Wireless Controller"]);
        assert_eq!(current(), GamepadInputNames::SONY); // "less"
        check_for_sony_controller(&["DualSense", "Xbox One"]);
        assert_eq!(current(), GamepadInputNames::XBOX);
        check_for_sony_controller(&["Xbox One", "DualShock 4"]);
        assert_eq!(current(), GamepadInputNames::SONY);
        check_for_sony_controller::<&str>(&[]);
        assert_eq!(current(), GamepadInputNames::SONY);
        reset();
    }

    #[test]
    fn update_switches_on_gamepad_type_change() {
        let _guard = LOCK.lock().unwrap();
        reset();
        let mut switcher = GamepadSwitcher::default();
        let ds4 = GamepadInfo {
            type_name: "DualShock4GamepadHID".into(),
            is_dual_shock: true,
        };
        switcher.update(Vec::new(), Some(&ds4));
        assert_eq!(current(), GamepadInputNames::SONY);
        // Same type again: nothing is re-applied.
        use_xbox_inputs();
        switcher.update(Vec::new(), Some(&ds4));
        assert_eq!(current(), GamepadInputNames::XBOX);
        reset();
    }
}
