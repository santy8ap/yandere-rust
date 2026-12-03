use std::path::Path;
use std::{fs, time::SystemTime};

use yandere_core::disclaimer::{DisclaimerAction, DisclaimerState};
use yandere_core::enums::InputDeviceType::{Gamepad, MouseAndKeyboard};
use yandere_core::math::Color;
use yandere_core::names::scene_names::*;
use yandere_core::resolution::{ResolutionAction, ResolutionInput, ResolutionMenu, ScreenState};
use yandere_core::sponsor::SponsorConfig;
use yandere_core::welcome::{WelcomeAction, WelcomeConfig};
use yandere_core::{application_globals, game_globals, prefs};

#[test]
fn boot_path_uses_two_different_inputs_and_reaches_the_title_after_sponsors() {
    prefs::reset();
    let assets = Path::new("tests/fixtures/no_welcome_override");
    let mut resolution = ResolutionMenu::default();
    resolution.poll_start(assets, 0).unwrap();
    resolution.poll_start(assets, 0).unwrap();
    let screen = ScreenState {
        width: 1280,
        height: 720,
        fullscreen: false,
    };
    resolution.update(
        ResolutionInput {
            confirm_released: true,
            ..Default::default()
        },
        screen,
        Gamepad,
        0.5,
    );
    let actions = resolution.update(Default::default(), screen, Gamepad, 0.5);
    let [ResolutionAction::LoadScene(first)] = actions.as_slice() else {
        panic!("expected first warning");
    };
    assert_eq!(*first, DISCLAIMER_SCENE);
    let mut warning = DisclaimerState::from_scene(first).unwrap();
    assert_eq!(
        warning.update_with_device(0.5, false, true, false, Gamepad),
        DisclaimerAction::None
    );
    assert!(warning.fade);
    assert_eq!(warning.darkness, Color::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(
        warning.update_with_device(0.999 / 2.0, false, false, false, MouseAndKeyboard),
        DisclaimerAction::None
    );
    assert_eq!(game_globals::last_input_type(), Gamepad as i32);
    let DisclaimerAction::LoadScene(second) =
        warning.update_with_device(0.01, false, false, false, MouseAndKeyboard)
    else {
        panic!("expected second warning");
    };
    assert_eq!(second, YOU_TUBE_WARNING_SCENE);
    assert_eq!(game_globals::last_input_type(), MouseAndKeyboard as i32);
    let mut warning = DisclaimerState::from_scene(second).unwrap();
    warning.update_with_device(0.5, false, true, false, Gamepad);
    assert!(!warning.fade);
    warning.update_with_device(0.0, false, false, true, Gamepad);
    assert_eq!(warning.darkness, Color::new(1.0, 1.0, 1.0, 0.0));
    assert_eq!(
        warning.update_with_device(0.5, false, false, false, Gamepad),
        DisclaimerAction::LoadScene(WELCOME_SCENE)
    );
    assert_eq!(game_globals::last_input_type(), Gamepad as i32);

    let mut requests = Vec::new();
    let mut welcome = WelcomeConfig::default()
        .start(assets, true, |a| requests.push(a))
        .unwrap();
    assert_eq!(
        requests,
        [
            WelcomeAction::SetTimeScale(1.0),
            WelcomeAction::LockAndHideCursor
        ]
    );
    assert_eq!(application_globals::version_number(), 0.573);
    for next in 1..=9 {
        assert_eq!(welcome.update(0.5, next == 9), None);
        assert_eq!(welcome.current_label(), next);
    }
    assert_eq!(welcome.update(0.5, false), None);
    assert_eq!(welcome.update(0.0, true), None);
    assert_eq!(welcome.update(0.5, false), Some(SPONSOR_SCENE));
    let mut sponsors = SponsorConfig::default().start(|scale| assert_eq!(scale, 1.0));
    assert_eq!(sponsors.update(0.5, false), None);
    assert_eq!(sponsors.update(0.5, true), None);
    assert_eq!(sponsors.update(0.5, false), Some(NEW_TITLE_SCENE));
}

#[test]
fn file_override_uses_exact_decoded_text_and_preserves_startup_request_order() {
    prefs::reset();
    game_globals::set_profile(3);
    let unique = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("welcome-test-{}-{unique}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("Fun.txt");
    let config = WelcomeConfig {
        april_fools: true,
        text: "10",
        ..Default::default()
    };
    let mut requests = Vec::new();
    config.start(&root, false, |a| requests.push(a)).unwrap();
    assert_eq!(
        requests,
        [
            WelcomeAction::UseJokeLabels,
            WelcomeAction::SetTimeScale(1.0),
            WelcomeAction::LockAndHideCursor,
            WelcomeAction::Quit,
            WelcomeAction::LoadScene(VERY_FUN_SCENE)
        ]
    );
    assert_eq!(prefs::get_float("Profile_3_VersionNumber"), 0.573);
    for (bytes, expected) in [
        (&[][..], None),
        (&[0xff, 0xfe, b'6', 0, b'9', 0], Some(VERY_FUN_SCENE)),
        (b"666", Some(VERY_FUN_SCENE)),
        (b"10\n", Some(FUN_SCENE)),
        (b"01", Some(FUN_SCENE)),
        (b"11", Some(FUN_SCENE)),
    ] {
        fs::write(&file, bytes).unwrap();
        let mut target = None;
        config
            .start(&root, true, |action| {
                if let WelcomeAction::LoadScene(scene) = action {
                    target = Some(scene);
                }
            })
            .unwrap();
        assert_eq!(target, expected);
    }
    fs::remove_file(file).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn escape_takes_priority_without_changing_the_device_or_requesting_a_load() {
    prefs::reset();
    game_globals::set_last_input_type(Gamepad as i32);
    let mut warning = DisclaimerState::from_scene(DISCLAIMER_SCENE).unwrap();
    assert_eq!(
        warning.update_with_device(0.5, true, true, true, MouseAndKeyboard),
        DisclaimerAction::Quit
    );
    assert!(!warning.fade);
    assert_eq!(game_globals::last_input_type(), Gamepad as i32);
    assert!(DisclaimerState::from_scene(WELCOME_SCENE).is_none());
}
