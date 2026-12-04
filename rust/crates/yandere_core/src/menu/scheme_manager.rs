//! Control Scheme Manager - Handle input mappings

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AxisType {
    KeyOrMouseButton,
    MouseMovement,
    JoystickAxis,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AxisBinding {
    pub axis_name: String,
    pub positive_key: String,
    pub negative_key: String,
    pub alt_positive_key: String,
    pub alt_negative_key: String,
    pub gravity: f32,
    pub dead_zone: f32,
    pub sensitivity: f32,
    pub snap: bool,
    pub invert: bool,
    pub type_: AxisType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlScheme {
    pub name: String,
    pub bindings: Vec<AxisBinding>,
    pub is_default: bool,
    pub is_custom: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AxisOption {
    pub name: String,
    pub description: String,
    pub available_axes: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SchemeManagerScript {
    pub schemes: Vec<ControlScheme>,
    pub current_scheme: usize,
    pub editing_scheme: Option<usize>,
    pub axis_options: Vec<AxisOption>,
}

impl SchemeManagerScript {
    pub fn new() -> Self {
        let mut mgr = Self::default();
        mgr.create_default_schemes();
        mgr
    }

    fn create_default_schemes(&mut self) {
        // Keyboard/Mouse scheme
        self.schemes.push(ControlScheme {
            name: "Keyboard & Mouse".to_string(),
            bindings: vec![
                AxisBinding { axis_name: "Horizontal".into(), positive_key: "d".into(), negative_key: "a".into(), alt_positive_key: "right".into(), alt_negative_key: "left".into(), gravity: 3.0, dead_zone: 0.001, sensitivity: 1.0, snap: true, invert: false, type_: AxisType::KeyOrMouseButton },
                AxisBinding { axis_name: "Vertical".into(), positive_key: "w".into(), negative_key: "s".into(), alt_positive_key: "up".into(), alt_negative_key: "down".into(), gravity: 3.0, dead_zone: 0.001, sensitivity: 1.0, snap: true, invert: false, type_: AxisType::KeyOrMouseButton },
                AxisBinding { axis_name: "Mouse X".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.0, sensitivity: 1.0, snap: false, invert: false, type_: AxisType::MouseMovement },
                AxisBinding { axis_name: "Mouse Y".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.0, sensitivity: 1.0, snap: false, invert: true, type_: AxisType::MouseMovement },
                AxisBinding { axis_name: "Jump".into(), positive_key: "space".into(), negative_key: "".into(), alt_positive_key: "joystick button 0".into(), alt_negative_key: "".into(), gravity: 1000.0, dead_zone: 0.001, sensitivity: 1.0, snap: true, invert: false, type_: AxisType::KeyOrMouseButton },
                AxisBinding { axis_name: "Crouch".into(), positive_key: "left ctrl".into(), negative_key: "".into(), alt_positive_key: "joystick button 1".into(), alt_negative_key: "".into(), gravity: 1000.0, dead_zone: 0.001, sensitivity: 1.0, snap: true, invert: false, type_: AxisType::KeyOrMouseButton },
                AxisBinding { axis_name: "Run".into(), positive_key: "left shift".into(), negative_key: "".into(), alt_positive_key: "joystick button 2".into(), alt_negative_key: "".into(), gravity: 1000.0, dead_zone: 0.001, sensitivity: 1.0, snap: true, invert: false, type_: AxisType::KeyOrMouseButton },
            ],
            is_default: true,
            is_custom: false,
        });

        // Gamepad scheme
        self.schemes.push(ControlScheme {
            name: "Gamepad".to_string(),
            bindings: vec![
                AxisBinding { axis_name: "Horizontal".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.19, sensitivity: 1.0, snap: false, invert: false, type_: AxisType::JoystickAxis },
                AxisBinding { axis_name: "Vertical".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.19, sensitivity: 1.0, snap: false, invert: false, type_: AxisType::JoystickAxis },
                AxisBinding { axis_name: "Mouse X".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.19, sensitivity: 1.0, snap: false, invert: false, type_: AxisType::JoystickAxis },
                AxisBinding { axis_name: "Mouse Y".into(), positive_key: "".into(), negative_key: "".into(), alt_positive_key: "".into(), alt_negative_key: "".into(), gravity: 0.0, dead_zone: 0.19, sensitivity: 1.0, snap: false, invert: true, type_: AxisType::JoystickAxis },
            ],
            is_default: false,
            is_custom: false,
        });

        self.current_scheme = 0;
    }

    pub fn get_current_scheme(&self) -> &ControlScheme {
        &self.schemes[self.current_scheme]
    }

    pub fn set_scheme(&mut self, index: usize) {
        if index < self.schemes.len() {
            self.current_scheme = index;
        }
    }
}