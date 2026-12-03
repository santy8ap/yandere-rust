use std::fs;
use std::path::Path;

use crate::streaming_text::decode as settings_text;
use crate::{game_globals, option_globals};

pub(super) fn apply_settings_file(streaming_assets: &Path) {
    let Ok(bytes) = fs::read(streaming_assets.join("Settings.txt")) else {
        return;
    };
    // The scene immediately forces windowed mode after reading FullScreen=1.
    if settings_text(&bytes).contains("CensorBlood=1") {
        game_globals::set_censor_blood(true);
    }
}

/// Effects enabled in the resolution scene after applying the player's preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphicsOptions {
    pub fog: bool,
    pub antialiasing: bool,
    pub ambient_occlusion: bool,
    pub depth_of_field: bool,
    pub motion_blur: bool,
    pub bloom: bool,
    pub chromatic_aberration: bool,
    pub vignette: bool,
}

pub(super) fn reset_graphics() -> GraphicsOptions {
    if option_globals::subtitle_size() < 1 {
        option_globals::set_subtitle_size(2);
        option_globals::set_sensitivity(3);
        option_globals::set_depth_of_field(true);
        option_globals::set_disable_scanlines(true);
    }

    let graphics = GraphicsOptions {
        fog: option_globals::fog(),
        antialiasing: !option_globals::disable_post_aliasing(),
        ambient_occlusion: !option_globals::disable_obscurance(),
        depth_of_field: option_globals::depth_of_field(),
        motion_blur: option_globals::motion_blur(),
        bloom: !option_globals::disable_bloom(),
        chromatic_aberration: !option_globals::disable_abberation(),
        vignette: !option_globals::disable_vignette(),
    };

    if option_globals::draw_distance() < 10 {
        option_globals::set_draw_distance(350);
        option_globals::set_draw_distance_limit(350);
    }
    game_globals::set_vtuber_id(0);
    graphics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    #[test]
    fn settings_text_detects_byte_order_marks() {
        let text = "🎮設定 CensorBlood=10";
        assert_eq!(settings_text(text.as_bytes()), text);
        let mut utf8 = vec![0xef, 0xbb, 0xbf];
        utf8.extend_from_slice(text.as_bytes());
        assert_eq!(settings_text(&utf8), text);
        for little_endian in [true, false] {
            let mut utf16 = if little_endian {
                vec![0xff, 0xfe]
            } else {
                vec![0xfe, 0xff]
            };
            utf16.extend(text.encode_utf16().flat_map(|unit| {
                if little_endian {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                }
            }));
            assert_eq!(settings_text(&utf16), text);
            let mut utf32 = if little_endian {
                vec![0xff, 0xfe, 0, 0]
            } else {
                vec![0, 0, 0xfe, 0xff]
            };
            utf32.extend(text.chars().map(u32::from).flat_map(|unit| {
                if little_endian {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                }
            }));
            assert_eq!(settings_text(&utf32), text);
        }
    }

    #[test]
    fn settings_file_enables_censorship_only_on_exact_substring() {
        prefs::reset();
        game_globals::set_profile(2);
        let assets = std::env::temp_dir().join(format!(
            "yandere-resolution-settings-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&assets).unwrap();
        let path = assets.join("Settings.txt");
        fs::write(&path, "FullScreen=1\ncensorblood=1\nCensorBlood =1").unwrap();
        apply_settings_file(&assets);
        assert!(!game_globals::censor_blood());
        fs::write(&path, "comment: prefixCensorBlood=10suffix").unwrap();
        apply_settings_file(&assets);
        assert!(game_globals::censor_blood());
        fs::write(&path, "CensorBlood=0").unwrap();
        apply_settings_file(&assets);
        assert!(game_globals::censor_blood());
        fs::remove_file(&path).unwrap();
        apply_settings_file(&assets);
        assert!(game_globals::censor_blood());
        fs::remove_dir(&assets).unwrap();
    }

    #[test]
    fn graphics_initializes_preferences_and_enables_default_effects() {
        prefs::reset();
        option_globals::set_subtitle_size(-1);
        option_globals::set_draw_distance(9);
        option_globals::set_draw_distance_limit(100);
        game_globals::set_vtuber_id(3);
        assert_eq!(
            reset_graphics(),
            GraphicsOptions {
                fog: false,
                antialiasing: true,
                ambient_occlusion: true,
                depth_of_field: true,
                motion_blur: false,
                bloom: true,
                chromatic_aberration: true,
                vignette: true,
            }
        );
        assert_eq!(option_globals::subtitle_size(), 2);
        assert_eq!(option_globals::sensitivity(), 3);
        assert!(option_globals::disable_scanlines());
        assert_eq!(option_globals::draw_distance(), 350);
        assert_eq!(option_globals::draw_distance_limit(), 350);
        assert_eq!(game_globals::vtuber_id(), 0);
    }

    #[test]
    fn graphics_applies_existing_options_at_thresholds() {
        prefs::reset();
        option_globals::set_subtitle_size(1);
        option_globals::set_sensitivity(7);
        option_globals::set_draw_distance(10);
        option_globals::set_draw_distance_limit(9);
        option_globals::set_fog(true);
        option_globals::set_disable_post_aliasing(true);
        option_globals::set_disable_obscurance(true);
        option_globals::set_motion_blur(true);
        option_globals::set_disable_bloom(true);
        option_globals::set_disable_abberation(true);
        option_globals::set_disable_vignette(true);
        game_globals::set_vtuber_id(8);
        assert_eq!(
            reset_graphics(),
            GraphicsOptions {
                fog: true,
                antialiasing: false,
                ambient_occlusion: false,
                depth_of_field: false,
                motion_blur: true,
                bloom: false,
                chromatic_aberration: false,
                vignette: false,
            }
        );
        assert_eq!(option_globals::subtitle_size(), 1);
        assert_eq!(option_globals::sensitivity(), 7);
        assert!(!option_globals::disable_scanlines());
        assert_eq!(option_globals::draw_distance(), 10);
        assert_eq!(option_globals::draw_distance_limit(), 9);
        assert_eq!(game_globals::vtuber_id(), 0);
    }
}
