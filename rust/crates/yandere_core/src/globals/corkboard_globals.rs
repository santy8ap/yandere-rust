//! Port of `CorkboardGlobals.cs`.
//!
//! The original `DeleteAll` does not delete the corkboard keys; it resets all
//! 100 photo/string slots to zero.  Keep that behavior.

use crate::game_globals;
use crate::prefs;

pub fn delete_all() {
    let profile = game_globals::profile();
    for i in 0..100 {
        let photo = format!("Profile_{profile}_CorkboardPhoto_{i}");
        prefs::set_int(&format!("{photo}_Exists"), 0);
        prefs::set_int(&format!("{photo}_PhotoID"), 0);
        prefs::set_float(&format!("{photo}_PositionX"), 0.0);
        prefs::set_float(&format!("{photo}_PositionY"), 0.0);
        prefs::set_float(&format!("{photo}_PositionZ"), 0.0);
        prefs::set_float(&format!("{photo}_RotationX"), 0.0);
        prefs::set_float(&format!("{photo}_RotationY"), 0.0);
        prefs::set_float(&format!("{photo}_RotationZ"), 0.0);
        prefs::set_float(&format!("{photo}_ScaleX"), 0.0);
        prefs::set_float(&format!("{photo}_ScaleY"), 0.0);
        prefs::set_float(&format!("{photo}_ScaleZ"), 0.0);

        let string = format!("Profile_{profile}_CorkboardString_{i}");
        prefs::set_int(&format!("{string}_Exists"), 0);
        prefs::set_float(&format!("{string}_PositionX"), 0.0);
        prefs::set_float(&format!("{string}_PositionY"), 0.0);
        prefs::set_float(&format!("{string}_PositionZ"), 0.0);

        let string2 = format!("Profile_{profile}_CorkboardString2_{i}");
        prefs::set_float(&format!("{string2}_PositionX"), 0.0);
        prefs::set_float(&format!("{string2}_PositionY"), 0.0);
        prefs::set_float(&format!("{string2}_PositionZ"), 0.0);
    }
}
