use yandere_core::math::Vector3;
use yandere_core::tape_player_script::{
    TapePlayerCommand, TapePlayerComponent, TapePlayerObject, TapePlayerScript,
    TapePlayerTransform, TapePlayerUpdateContext,
};

#[test]
fn constructor_preserves_exactly_the_seventeen_cil_fields() {
    let player = TapePlayerScript::new();
    let json = serde_json::to_value(player).unwrap();
    let object = json.as_object().unwrap();

    assert_eq!(object.len(), 17);
    for field in [
        "TapePlayerMenu",
        "PromptBar",
        "Yandere",
        "Prompt",
        "RWButton",
        "FFButton",
        "TapePlayerCamera",
        "TaskTapePlayer",
        "NoteWindow",
        "Tape",
    ] {
        assert!(json[field].is_null(), "{field} must default to null");
    }
    assert!(json["Rolls"].as_array().unwrap().is_empty());
    for field in [
        "MelodyRecording",
        "FastForward",
        "Eighties",
        "Rewind",
        "Spin",
    ] {
        assert_eq!(json[field], false, "{field} must default to false");
    }
    assert_eq!(json["SpinSpeed"], 0.0);
}

#[test]
fn start_modern_only_hides_the_tape() {
    let mut player = TapePlayerScript::new();

    let commands = player.start(false);

    assert!(!player.Eighties);
    assert_eq!(
        commands,
        vec![TapePlayerCommand::SetActive {
            object: TapePlayerObject::Tape,
            active: false,
        }]
    );
}

#[test]
fn start_eighties_turns_the_prompt_into_a_disabled_pick_up_prompt() {
    let mut player = TapePlayerScript::new();

    let commands = player.start(true);

    assert!(player.Eighties);
    assert_eq!(
        commands,
        vec![
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::Tape,
                active: false,
            },
            TapePlayerCommand::SetPromptText {
                index: 0,
                text: "Pick Up".into(),
            },
            TapePlayerCommand::SetPromptLabel {
                index: 0,
                text: "     Pick Up".into(),
            },
            TapePlayerCommand::HidePrompt,
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::Prompt,
                enabled: false,
            },
        ]
    );
}

#[test]
fn update_with_hidden_menu_and_inactive_prompt_does_nothing() {
    let mut player = TapePlayerScript::new();
    player.FastForward = true;
    player.Rewind = true;
    player.Spin = true;
    player.SpinSpeed = 3.0;

    let commands = player.update(TapePlayerUpdateContext::default());

    assert!(commands.is_empty());
    assert_eq!(player.SpinSpeed, 3.0);
}

#[test]
fn update_modern_prompt_opens_the_menu_and_emits_every_unity_effect_in_order() {
    let mut player = TapePlayerScript::new();

    let commands = player.update(TapePlayerUpdateContext {
        prompt_circle0_fill: 0.0,
        tape_player_menu_show: false,
        ..Default::default()
    });

    assert_eq!(
        commands,
        vec![
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::YandereHeartCamera,
                enabled: false,
            },
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::YandereRpgCamera,
                enabled: false,
            },
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::MenuTimeBar,
                active: true,
            },
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::MenuList,
                active: true,
            },
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::TapePlayerCamera,
                enabled: true,
            },
            TapePlayerCommand::UpdateMenuLabels,
            TapePlayerCommand::SetMenuShow(true),
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::NoteWindow,
                active: false,
            },
            TapePlayerCommand::SetYandereCanMove(false),
            TapePlayerCommand::SetYandereHudAlpha(0.0),
            TapePlayerCommand::SetTimeScale(0.0001),
            TapePlayerCommand::ClearPromptBarButtons,
            TapePlayerCommand::SetPromptBarLabel {
                index: 1,
                text: "EXIT".into(),
            },
            TapePlayerCommand::SetPromptBarLabel {
                index: 4,
                text: "CHOOSE".into(),
            },
            TapePlayerCommand::SetPromptBarLabel {
                index: 5,
                text: "CATEGORY".into(),
            },
            TapePlayerCommand::CheckMenuSelection,
            TapePlayerCommand::SetPromptBarShow(true),
            TapePlayerCommand::HidePrompt,
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::Prompt,
                enabled: false,
            },
        ]
    );
}

#[test]
fn update_eighties_prompt_switches_to_the_task_tape_player() {
    let mut player = TapePlayerScript::new();
    player.Eighties = true;

    let commands = player.update(TapePlayerUpdateContext {
        prompt_circle0_fill: 0.0,
        tape_player_menu_show: false,
        ..Default::default()
    });

    assert_eq!(
        commands,
        vec![
            TapePlayerCommand::SetInventoryTapePlayer(true),
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::TapePlayer,
                active: false,
            },
            TapePlayerCommand::HidePrompt,
            TapePlayerCommand::SetEnabled {
                component: TapePlayerComponent::Prompt,
                enabled: false,
            },
            TapePlayerCommand::SetActive {
                object: TapePlayerObject::TaskTapePlayer,
                active: true,
            },
        ]
    );
}

#[test]
fn update_visible_menu_spins_rolls_and_returns_unpressed_buttons_to_neutral() {
    let mut player = TapePlayerScript::new();
    player.Spin = true;
    player.SpinSpeed = 3.0;

    let commands = player.update(TapePlayerUpdateContext {
        prompt_circle0_fill: 1.0,
        tape_player_menu_show: true,
        roll0_euler: Vector3::new(1.0, 2.0, 3.0),
        roll1_euler: Vector3::new(4.0, 5.0, 6.0),
        ..Default::default()
    });
    let spin_delta = 0.01666666753590107 * 360.0 * 3.0;

    assert_eq!(
        commands,
        vec![
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::Roll0,
                value: Vector3::new(1.0, 2.0 + spin_delta, 3.0),
            },
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::Roll1,
                value: Vector3::new(4.0, 5.0 + spin_delta, 6.0),
            },
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::FFButton,
                value: Vector3::ZERO,
            },
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::RWButton,
                value: Vector3::ZERO,
            },
        ]
    );
    assert_eq!(player.SpinSpeed, 1.0);
}

#[test]
fn update_rewind_tilts_buttons_and_overrides_fast_forward_speed() {
    let mut player = TapePlayerScript::new();
    player.FastForward = true;
    player.Rewind = true;
    player.SpinSpeed = 3.0;

    let commands = player.update(TapePlayerUpdateContext {
        prompt_circle0_fill: 1.0,
        tape_player_menu_show: true,
        ff_button_euler: Vector3::new(0.0, 10.0, 20.0),
        rw_button_euler: Vector3::new(0.0, 30.0, 40.0),
        ..Default::default()
    });

    assert_eq!(
        commands,
        vec![
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::FFButton,
                value: Vector3::new(1.6666666269302368, 10.0, 20.0),
            },
            TapePlayerCommand::SetLocalEuler {
                target: TapePlayerTransform::RWButton,
                value: Vector3::new(1.6666666269302368, 30.0, 40.0),
            },
        ]
    );
    assert_eq!(player.SpinSpeed, -2.0);
}
