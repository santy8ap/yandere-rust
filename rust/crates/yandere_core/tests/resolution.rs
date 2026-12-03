use std::path::Path;

use yandere_core::enums::InputDeviceType::{Gamepad, MouseAndKeyboard};
use yandere_core::math::{Color, Vector3};
use yandere_core::resolution::ResolutionAction::*;
use yandere_core::resolution::{ResolutionInput, ResolutionMenu, ScreenState, ShortcutInput};
use yandere_core::{game_globals, option_globals, prefs};

const SCREEN: ScreenState = ScreenState {
    width: 1680,
    height: 1050,
    fullscreen: false,
};

fn initialized(quality: usize) -> ResolutionMenu {
    let mut menu = ResolutionMenu::default();
    let assets = Path::new("tests/fixtures/missing_resolution_settings");
    assert!(menu.poll_start(assets, quality).unwrap().is_none());
    assert!(menu.poll_start(assets, quality).unwrap().is_some());
    menu
}

#[test]
fn startup_yields_once_and_the_sprite_and_fade_clock_keep_distinct_state() {
    prefs::reset();
    option_globals::set_resolution_id(4);
    let assets = Path::new("tests/fixtures/missing_resolution_settings");
    let mut menu = ResolutionMenu::default();
    assert_eq!(menu.selected_row(), 4);
    assert_eq!(menu.highlight, Vector3::new(-307.5, -150.0, 0.0));
    assert_eq!(menu.darkness, Color::new(1.0, 1.0, 1.0, 0.0));
    assert_eq!(menu.labels().size, "XXXX x XXXX");
    assert!(menu.poll_start(assets, 5).unwrap().is_none());
    menu.update(Default::default(), SCREEN, Gamepad, 0.25);
    assert_eq!(menu.darkness.a, 0.5);
    assert_eq!(menu.poll_start(assets, 6).unwrap_err().0, 6);
    assert_eq!(option_globals::resolution_id(), 4);
    let start = menu.poll_start(assets, 5).unwrap().unwrap();
    assert_eq!(
        start.window,
        ScreenState {
            width: 1280,
            height: 720,
            fullscreen: false
        }
    );
    assert!(!start.cursor_visible);
    assert_eq!(start.culture, "en-us");
    assert_eq!(option_globals::resolution_id(), 0);
    assert_eq!(menu.labels().size, "1280 x 720");
    assert_eq!(menu.labels().fullscreen, "No");
    assert_eq!(menu.labels().quality, "Low (1/8 Res Textures)");
    assert_eq!(menu.darkness, Color::WHITE);
    menu.update(Default::default(), SCREEN, Gamepad, 0.0);
    assert_eq!(menu.darkness.a, 0.5);
    assert!(menu.poll_start(assets, 0).unwrap().is_none());
}

#[test]
fn navigating_display_modes_uses_the_engine_window_observed_on_that_frame() {
    prefs::reset();
    let mut menu = initialized(0);
    let input = ResolutionInput {
        down: true,
        left: true,
        ..Default::default()
    };
    let engine_fullscreen = ScreenState {
        fullscreen: true,
        ..SCREEN
    };
    assert!(
        menu.update(input, engine_fullscreen, Gamepad, 0.25)
            .is_empty()
    );
    assert_eq!(
        menu.update(input, engine_fullscreen, Gamepad, 0.25),
        [
            PlayAudio,
            SetResolution {
                width: 3840,
                height: 2160,
                fullscreen: true
            },
            PlayAudio,
        ]
    );
    assert_eq!(menu.selected_row(), 1);
    assert_eq!(option_globals::resolution_id(), 4);
    assert_eq!(menu.labels().size, "3840 x 2160");
    assert_eq!(menu.highlight, Vector3::new(-307.5, 150.0, 0.0));
    // Opposite vertical presses each play a sound. Right wins over Left.
    let opposite = ResolutionInput {
        down: true,
        up: true,
        left: true,
        right: true,
        ..Default::default()
    };
    assert_eq!(
        menu.update(opposite, SCREEN, Gamepad, 0.0),
        [
            PlayAudio,
            PlayAudio,
            SetResolution {
                width: 1280,
                height: 720,
                fullscreen: false
            },
            PlayAudio,
        ]
    );
    assert_eq!(
        menu.update(input, SCREEN, Gamepad, 0.0),
        [
            PlayAudio,
            SetResolution {
                width: 1680,
                height: 1050,
                fullscreen: true
            },
            PlayAudio,
        ]
    );
    assert_eq!(menu.labels().fullscreen, "Yes");
    assert_eq!(option_globals::resolution_id(), 0);
    assert!(!option_globals::windowed_mode());
}

#[test]
fn quality_label_reads_the_active_preset_but_navigation_starts_at_index_zero() {
    prefs::reset();
    let mut menu = initialized(4);
    assert_eq!(menu.labels().quality, "Low (1/4 Res Textures)");
    let first = ResolutionInput {
        up: true,
        right: true,
        left: true,
        ..Default::default()
    };
    assert_eq!(
        menu.update(first, SCREEN, Gamepad, 0.5),
        [
            PlayAudio,
            SetQuality {
                index: 1,
                apply_expensive_changes: true
            },
            PlayAudio,
        ]
    );
    assert_eq!(menu.labels().quality, "Max (1/2 Res Textures)");
    let left = ResolutionInput {
        left: true,
        ..Default::default()
    };
    menu.update(left, SCREEN, Gamepad, 0.0);
    assert_eq!(
        menu.update(left, SCREEN, Gamepad, 0.0),
        [
            SetQuality {
                index: 5,
                apply_expensive_changes: true
            },
            PlayAudio,
        ]
    );
}

#[test]
fn confirm_on_release_latches_black_fade_and_records_device_at_the_strict_threshold() {
    prefs::reset();
    let mut menu = initialized(0);
    let held = ResolutionInput {
        shortcuts: ShortcutInput {
            a: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(menu.update(held, SCREEN, Gamepad, 0.5).is_empty());
    assert_eq!(menu.darkness, Color::new(1.0, 1.0, 1.0, 0.0));
    let release = ResolutionInput {
        confirm_released: true,
        ..Default::default()
    };
    assert_eq!(
        menu.update(release, SCREEN, Gamepad, 0.0),
        [SelectConfirmClip, PlayAudio]
    );
    assert_eq!(menu.darkness, Color::CLEAR);
    assert!(
        menu.update(Default::default(), SCREEN, Gamepad, 0.999 / 2.0)
            .is_empty()
    );
    assert_eq!(menu.darkness.a, 0.999);
    assert_eq!(game_globals::last_input_type(), 0);
    let with_shortcut = ResolutionInput {
        shortcuts: ShortcutInput {
            lb: true,
            rb: true,
            b: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        menu.update(with_shortcut, SCREEN, MouseAndKeyboard, 0.01),
        [LoadScene("DisclaimerScene"), LoadScene("StreetScene"),]
    );
    assert_eq!(game_globals::last_input_type(), MouseAndKeyboard as i32);
    assert!(menu.debug_menu_visible);
}
