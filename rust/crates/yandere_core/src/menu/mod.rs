//! Complete menu system ported from Yandere Simulator's Assembly-CSharp.dll

pub mod title_menu;
pub mod pause_screen;
pub mod save_load;
pub mod audio_menu;
pub mod settings;
pub mod scheme_manager;
pub mod inventory;
pub mod weapon_menu;
pub mod student_info;
pub mod hud;
pub mod hud2;
pub mod localization;
pub mod manager;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MenuState {
    Title,
    Main,
    Pause,
    Inventory,
    Weapon,
    StudentInfo,
    Audio,
    Settings,
    Schemes,
    SaveLoad,
    MissionMode,
    Extras,
    Credits,
    None,
}

pub use title_menu::TitleMenuScript;
pub use pause_screen::{PauseScreenScript, PauseSubMenu};
pub use save_load::{SaveLoadMenuScript, SaveSlot};
pub use audio_menu::{AudioMenuScript, VolumeCategory};
pub use settings::{SettingsScript, Difficulty, ControlSchemeType, ColorblindMode, FontSize, KeyBinding};
pub use scheme_manager::{SchemeManagerScript, ControlScheme, AxisBinding, AxisOption, AxisType};
pub use inventory::{InventoryMenuScript, InventorySlot, InventoryCategory};
pub use weapon_menu::{WeaponMenuScript, WeaponSlot};
pub use student_info::StudentInfoMenuScript;
pub use hud::{SanityMeter, HealthMeter, BloodinessMeter, ReputationMeter, ReputationStanding, MoneyDisplay, ClockDisplay, ClubDisplay};
pub use hud2::{HUD, ObjectiveDisplay};
pub use localization::UILocalize;
pub use manager::{MenuManager, MenuState as ManagerMenuState};