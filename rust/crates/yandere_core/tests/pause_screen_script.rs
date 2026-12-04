use yandere_core::math::{Color, Vector3};
use yandere_core::pause_screen_script::{
    PauseAction, PauseAudioClip, PauseExitPhoneContext, PauseInput, PauseJumpToQuitContext,
    PauseSaveContext, PauseScreenCommand as Command, PauseScreenScript, PauseStartContext,
    PauseStudentState, PauseTarget as Target, PauseUpdateContext,
};

#[test]
fn constructor_matches_cil_and_all_99_fields_are_serialized() {
    let screen = PauseScreenScript::new();
    assert_eq!(screen.LastSelected, 1);
    assert_eq!(screen.Selected, 1);
    assert_eq!(screen.Row, 1);
    assert_eq!(screen.Column, 2);
    assert_eq!(screen.Speed, 0.0);
    assert!(!screen.Show);

    let value = serde_json::to_value(&screen).unwrap();
    let object = value.as_object().unwrap();
    assert_eq!(object.len(), 99);
    for field in [
        "StudentInfoMenu",
        "YouTubeChatMenu",
        "SelectionNames",
        "EightiesPhoneShadows",
        "ShowMissionModeDetails",
        "SelectionsMade",
        "Reason",
    ] {
        assert!(object.contains_key(field), "missing field {field}");
    }
    assert!(!object.contains_key("active"));
    assert!(!object.contains_key("menu_options"));
}

#[test]
fn update_selection_wraps_grid_and_uses_save_reason() {
    let mut screen = PauseScreenScript::new();
    screen.SelectionNames = (0..=20).map(|i| format!("Option {i}")).collect();
    screen.Row = -1;
    screen.Column = 0;
    screen.AtSchool = true;
    screen.Reason = "blocked".into();

    let commands = screen.update_selection(0.5, 1.05);

    assert_eq!(screen.LastSelected, 1);
    assert_eq!(screen.SelectionsMade, 1);
    assert_eq!(screen.Row, 5);
    assert_eq!(screen.Column, 3);
    assert_eq!(screen.Selected, 18);
    assert!(commands.contains(&Command::SetText {
        target: Target::SelectionLabel,
        text: "Option 18".into(),
    }));
    assert!(commands.contains(&Command::SetAudioPitch(1.05)));
    assert!(commands.contains(&Command::PlayClip(PauseAudioClip::MenuSelect)));

    screen.Row = 2;
    screen.Column = 3;
    let commands = screen.update_selection(0.5, 1.0);
    assert_eq!(screen.Selected, 9);
    assert!(commands.contains(&Command::SetText {
        target: Target::SelectionLabel,
        text: "blocked".into(),
    }));
}

#[test]
fn schedule_quit_and_exit_routes_emit_their_engine_boundaries() {
    let mut screen = PauseScreenScript::new();
    let commands = screen.show_schedule_screen(false);
    assert!(screen.Sideways);
    assert!(screen.Show);
    assert!(commands.contains(&Command::SetActive {
        target: Target::Schedule,
        active: true,
    }));
    assert!(commands.contains(&Command::Invoke(PauseAction::ScheduleStart)));
    assert!(commands.contains(&Command::SetText {
        target: Target::PromptLabel(3),
        text: "Enable Hints".into(),
    }));

    let blocked = screen.jump_to_quit(PauseJumpToQuitContext {
        police_fade_out: true,
        ..Default::default()
    });
    assert!(blocked.is_empty());
    assert!(!screen.Quitting);

    let commands = screen.jump_to_quit(PauseJumpToQuitContext {
        rpg_camera_present: true,
        blur_present: true,
        ..Default::default()
    });
    assert!(screen.Quitting);
    assert!(screen.BypassPhone);
    assert!(!screen.ResettingDay);
    assert!(commands.contains(&Command::SetLocalPosition {
        target: Target::Root,
        value: Vector3::new(0.0, -1200.0, 0.0),
    }));
    assert!(commands.contains(&Command::Invoke(PauseAction::StopAiming)));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::YandereBlur,
        enabled: true,
    }));

    screen.Home = false;
    let commands = screen.exit_phone(PauseExitPhoneContext {
        laughing: true,
        subtitle_position: Vector3::new(4.0, 5.0, 6.0),
        ..Default::default()
    });
    assert!(!screen.Show);
    assert!(screen.CorrectingTime);
    assert!(commands.contains(&Command::SetLocalScale {
        target: Target::PromptParent,
        value: Vector3::new(1.0, 1.0, 1.0),
    }));
    assert!(commands.contains(&Command::SetLocalPosition {
        target: Target::YandereSubtitle,
        value: Vector3::new(0.0, 5.0, 6.0),
    }));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetYandereAudioVolume(1.0))));
}

#[test]
fn subtitle_blackening_disable_and_child_routes_match_cil() {
    let screen = PauseScreenScript::new();
    assert_eq!(
        screen.update_subtitle_size(2),
        vec![
            Command::SetLocalPosition {
                target: Target::SubtitlePanel,
                value: Vector3::new(0.0, 0.0, 1.0),
            },
            Command::SetLocalScale {
                target: Target::SubtitlePanel,
                value: Vector3::new(
                    0.0010000000474974513,
                    0.0010000000474974513,
                    0.0010000000474974513
                ),
            },
        ]
    );
    assert!(screen.update_subtitle_size(99).is_empty());

    let black = screen.blacken_all_text(2);
    assert_eq!(black.len(), 4);
    assert_eq!(
        black[0],
        Command::SetColor {
            target: Target::ChildLabel(0),
            value: Color::BLACK,
        }
    );
    assert_eq!(black[1], Command::SetLabelEffectNone(Target::ChildLabel(0)));

    let disable = screen.disable_everything();
    assert_eq!(disable.len(), 24);
    assert!(disable.contains(&Command::SetActive {
        target: Target::FavorBountyMenu,
        active: false,
    }));
    assert_eq!(
        disable.last(),
        Some(&Command::SetActive {
            target: Target::MainMenu,
            active: true,
        })
    );

    assert!(PauseScreenScript::has_active_children(&[
        false, true, false
    ]));
    assert!(!PauseScreenScript::has_active_children(&[false, false]));
    assert!(!PauseScreenScript::has_active_children(&[]));
}

fn save_context_with_student(update: impl FnOnce(&mut PauseStudentState)) -> PauseSaveContext {
    let mut student = PauseStudentState {
        student_id: 42,
        name: "Test Student".into(),
        ..Default::default()
    };
    update(&mut student);
    PauseSaveContext {
        students: vec![None, Some(student)],
        ..Default::default()
    }
}

#[test]
fn save_checks_every_student_blocking_rule_in_cil_order() {
    let cases: Vec<(fn(&mut PauseStudentState), &str)> = vec![
        (
            |s| s.alarmed = true,
            "You cannot save the game while a student is alarmed.",
        ),
        (
            |s| s.vomiting = true,
            "You cannot save the game while a student is vomiting.",
        ),
        (
            |s| s.eating_snack = true,
            "You cannot save the game while a student is eating a snack.",
        ),
        (
            |s| s.fleeing = true,
            "You cannot save the game while a student is fleeing in fear.",
        ),
        (
            |s| s.burning = true,
            "You cannot save the game while a student is burning to death.",
        ),
        (
            |s| s.guarding = true,
            "You cannot save the game while a student is guarding a corpse.",
        ),
        (
            |s| s.electrocuted = true,
            "You cannot save the game while a student is being electrocuted.",
        ),
        (
            |s| s.electrified = true,
            "You cannot save the game while a student is being electrocuted.",
        ),
        (
            |s| s.hunting = true,
            "You cannot save the game when a student is about to be murdered.",
        ),
        (
            |s| s.confessing = true,
            "You cannot save the game while a student is confessing their love.",
        ),
        (
            |s| s.investigating = true,
            "You cannot save the game while a student is investigating something.",
        ),
        (
            |s| s.camera_reacting = true,
            "You cannot save the game while a student is posing for a photograph.",
        ),
        (
            |s| s.searching_for_phone = true,
            "You cannot save the game while a student is searching for a lost phone.",
        ),
        (
            |s| s.wet = true,
            "You cannot save the game while a student is wet with any kind of liquid.",
        ),
        (
            |s| s.special_rival_death_reaction = true,
            "You cannot save the game while a student is reacting to a death or corpse.",
        ),
        (
            |s| s.tranquilized_on_ground = true,
            "You cannot save the game while a student is tranquilized and sleeping on the ground.",
        ),
    ];

    for (update, expected) in cases {
        let mut screen = PauseScreenScript::new();
        screen.AtSchool = true;
        let context = save_context_with_student(update);
        let commands = screen.check_if_save_possible(&context);
        assert_eq!(screen.Reason, expected);
        assert!(commands.contains(&Command::SetColor {
            target: Target::PhoneIcon(9),
            value: Color::new(1.0, 1.0, 1.0, 0.5),
        }));
        assert!(commands.contains(&Command::SetEnabled {
            target: Target::PhoneShadow(9),
            enabled: false,
        }));
    }

    let mut screen = PauseScreenScript::new();
    screen.AtSchool = true;
    let context = save_context_with_student(|s| {
        s.tranquilized_on_ground = true;
        s.tranq_case_victim = true;
    });
    screen.check_if_save_possible(&context);
    assert_ne!(
        screen.Reason,
        "You cannot save the game while a student is tranquilized and sleeping on the ground."
    );
}

#[test]
fn save_checks_world_rules_and_preserves_last_reason_precedence() {
    let cases: Vec<(fn(&mut PauseSaveContext), &str)> = vec![
        (|c| {
            c.robot_chan_hunting = true;
            c.students = vec![None, Some(PauseStudentState::default())];
        }, "You cannot save the game when a student is about to be murdered."),
        (|c| c.prompt_on_ground = true, "You cannot save the game while a key is on the ground."),
        (|c| c.yandere.invisible = true, "You cannot save the game while invisible."),
        (|c| c.mission_mode = true, "You cannot save the game during Mission Mode."),
        (|c| c.yandere.dragging = true, "You cannot save the game while dragging a dead body."),
        (|c| c.tarp_on_ground = true, "You cannot save the game while tarp is on the ground."),
        (|c| c.yandere.pick_up_present = true, "You cannot save the game while you are holding that object."),
        (|c| c.freezer_shove_phase = 1, "You cannot save the game while a student is freezing to death."),
        (|c| c.iron_maiden_has_corpse = true, "You cannot save the game while a corpse is inside the iron maiden."),
        (|c| c.bloody_clothing = 1, "You cannot save the game while bloody clothing is present at school."),
        (|c| c.woodchipper_bucket_attached = true, "You cannot save the game while a bucket is attached to a woodchipper."),
        (|c| c.limb_children = 1, "You cannot save the game while dismembered limbs are present at school."),
        (|c| c.container_body_parts = 1, "You cannot save the game while dismembered limbs are present at school."),
        (|c| c.garbage_children_active = vec![false, true], "You cannot save the game while dismembered limbs are present at school."),
        (|c| c.photo_evidence = 1, "You cannot save the game while a smartphone containing incriminating evidence is present at school."),
    ];

    for (update, expected) in cases {
        let mut screen = PauseScreenScript::new();
        screen.AtSchool = true;
        let mut context = PauseSaveContext::default();
        update(&mut context);
        screen.check_if_save_possible(&context);
        assert_eq!(screen.Reason, expected);
    }

    for rival_event in [false, true] {
        let mut screen = PauseScreenScript::new();
        screen.AtSchool = true;
        let index = if rival_event { 2 } else { 1 };
        let context = PauseSaveContext {
            rival_id: 2,
            students: vec![
                None,
                Some(PauseStudentState::default()),
                Some(PauseStudentState {
                    in_event: index == 2,
                    ..Default::default()
                }),
            ],
            ..Default::default()
        };
        let mut context = context;
        context.students[1].as_mut().unwrap().in_event = index == 1;
        screen.check_if_save_possible(&context);
        assert_eq!(
            screen.Reason,
            if rival_event {
                "You cannot save the game while a Rival Event is occuring."
            } else {
                "You cannot save the game while Senpai is in an event."
            }
        );
    }

    let mut screen = PauseScreenScript::new();
    screen.AtSchool = true;
    let context = PauseSaveContext {
        prompt_on_ground: true,
        photo_evidence: 1,
        ..Default::default()
    };
    screen.check_if_save_possible(&context);
    assert_eq!(screen.Reason, "You cannot save the game while a smartphone containing incriminating evidence is present at school.");
}

#[test]
fn save_resets_dead_events_and_updates_save_and_pass_time_icons() {
    let mut screen = PauseScreenScript::new();
    screen.AtSchool = true;
    let context = PauseSaveContext {
        students: vec![
            None,
            Some(PauseStudentState {
                alive: false,
                in_event: true,
                ..Default::default()
            }),
        ],
        ..Default::default()
    };
    let commands = screen.check_if_save_possible(&context);
    assert!(
        commands.contains(&Command::Invoke(PauseAction::SetStudentInEvent {
            index: 1,
            in_event: false,
        }))
    );
    assert!(commands.contains(&Command::SetColor {
        target: Target::PhoneIcon(9),
        value: Color::WHITE,
    }));
    assert!(commands.contains(&Command::SetAlpha {
        target: Target::PhoneIcon(3),
        value: 1.0,
    }));

    let context = PauseSaveContext {
        yandere: yandere_core::pause_screen_script::PauseYandereState {
            position_y: 101.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let commands = screen.check_if_save_possible(&context);
    assert!(commands.contains(&Command::SetAlpha {
        target: Target::PhoneIcon(3),
        value: 0.5,
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::EightiesPhoneShadow(3),
        enabled: false,
    }));
}

fn configured_screen() -> PauseScreenScript {
    let mut screen = PauseScreenScript::new();
    screen.SelectionNames = (0..=20).map(|i| format!("Option {i}")).collect();
    screen.PhoneIcons = (0..19).map(|i| Some(i + 100)).collect();
    screen.PhoneShadows = (0..19).map(|i| Some(i + 200)).collect();
    screen.EightiesPhoneIcons = (0..19).map(|i| Some(i + 300)).collect();
    screen.EightiesPhoneShadows = (0..19).map(|i| Some(i + 400)).collect();
    screen.EightiesSFX = (0..4).map(|i| Some(i + 500)).collect();
    screen
}

#[test]
fn start_modern_school_applies_global_icon_and_selection_rules() {
    let mut screen = configured_screen();
    screen.NewMissionModeWindow = Some(999);
    let context = PauseStartContext {
        active_scene: "SchoolScene".into(),
        multi_mission: true,
        no_info: true,
        mission_mode: true,
        week: 1,
        local_euler: Vector3::new(1.0, 2.0, 3.0),
        menu_select_pitch: 1.07,
        ..Default::default()
    };
    let mut random = || 1.07;
    let commands = screen.start(context, &mut random);

    assert!(screen.AtSchool);
    assert!(screen.MultiMission);
    assert!(screen.NoInfo);
    assert!(!screen.Eighties);
    assert!(!screen.CorrectingTime);
    assert_eq!(screen.Selected, 5);
    assert!(commands.contains(&Command::Invoke(PauseAction::SetHairPhysics(true))));
    assert!(!commands.contains(&Command::Invoke(PauseAction::SetMultiMission(false))));
    assert!(!commands.contains(&Command::SetActive {
        target: Target::MissionModeLabel,
        active: false,
    }));
    assert!(commands.contains(&Command::SetLocalEulerAngles {
        target: Target::Root,
        value: Vector3::new(1.0, 2.0, 0.0),
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::EightiesPhoneIcon(1),
        enabled: false,
    }));
    assert!(commands.contains(&Command::SetColor {
        target: Target::PhoneIcon(7),
        value: Color::new(1.0, 1.0, 1.0, 0.5),
    }));
    assert!(commands.contains(&Command::SetColor {
        target: Target::PhoneIcon(10),
        value: Color::WHITE,
    }));
    assert!(commands.contains(&Command::SetColor {
        target: Target::PhoneIcon(5),
        value: Color::new(1.0, 1.0, 1.0, 0.5),
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::PhoneShadow(18),
        enabled: false,
    }));
    assert!(commands.contains(&Command::SetText {
        target: Target::SelectionLabel,
        text: "Option 5".into(),
    }));
    assert!(commands.contains(&Command::SetActive {
        target: Target::HomeButton,
        active: false,
    }));
}

#[test]
fn start_eighties_home_swaps_widgets_audio_and_names() {
    let mut screen = configured_screen();
    screen.Home = true;
    screen.NewMissionModeWindow = Some(999);
    let mut colors = vec![Color::WHITE; 19];
    colors[1] = Color::new(0.1, 0.2, 0.3, 0.5);
    let context = PauseStartContext {
        active_scene: "HomeScene".into(),
        hair_physics: true,
        multi_mission: true,
        eighties: true,
        week: 2,
        phone_icon_colors: colors,
        ..Default::default()
    };
    let mut random = || 1.0;
    let commands = screen.start(context, &mut random);

    assert!(!screen.AtSchool);
    assert!(!screen.MultiMission);
    assert!(screen.Eighties);
    assert_eq!(screen.SelectionNames[5], "Ideas");
    assert_eq!(screen.SelectionNames[18], "Nothing");
    assert_eq!(screen.MenuSelect, Some(501));
    assert_eq!(screen.MenuForward, Some(502));
    assert_eq!(screen.MenuBack, Some(503));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetHairPhysics(false))));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetMultiMission(false))));
    assert!(commands.contains(&Command::SetActive {
        target: Target::MissionModeLabel,
        active: false,
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::EightiesPhoneIcon(1),
        enabled: true,
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::PhoneIcon(1),
        enabled: false,
    }));
    assert!(commands.contains(&Command::SetColor {
        target: Target::EightiesPhoneIcon(1),
        value: Color::new(0.1, 0.2, 0.3, 0.5),
    }));
    assert!(commands.contains(&Command::SetActive {
        target: Target::Notepad,
        active: true,
    }));
    assert!(commands.contains(&Command::SetActive {
        target: Target::Phone,
        active: false,
    }));
    assert!(commands.contains(&Command::SetActive {
        target: Target::NewMissionModeWindow,
        active: false,
    }));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::EightiesPhoneShadow(1),
        enabled: false,
    }));
}

fn shown_screen() -> PauseScreenScript {
    let mut screen = configured_screen();
    screen.Show = true;
    screen.PlayedSoundEffect = true;
    screen.EggsChecked = true;
    screen
}

fn basic_update_context() -> PauseUpdateContext {
    PauseUpdateContext {
        unscaled_delta_time: 0.1,
        ..Default::default()
    }
}

#[test]
fn update_opens_school_phone_only_through_valid_gate() {
    let mut screen = configured_screen();
    let context = PauseUpdateContext {
        input: PauseInput {
            start_down: true,
            ..Default::default()
        },
        student_manager_present: true,
        ..basic_update_context()
    };
    let mut random = || 1.03;
    let commands = screen.update(context, &mut random);
    assert!(screen.Show);
    assert!(!screen.Sideways);
    assert_eq!(screen.Speed, 1.0);
    assert_eq!(screen.Selected, 5);
    assert!(commands.contains(&Command::Invoke(PauseAction::StopAiming)));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetYandereVision(false))));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetYandereMopping(false))));
    assert!(commands.contains(&Command::SetLocalScale {
        target: Target::PromptParent,
        value: Vector3::ZERO,
    }));
    assert!(commands.contains(&Command::SetPromptBarVisible(true)));
    assert!(commands.contains(&Command::Log(
        "Checking to see if it's possible to save the game.".into()
    )));

    let mut blocked = configured_screen();
    let context = PauseUpdateContext {
        input: PauseInput {
            start_down: true,
            ..Default::default()
        },
        save: PauseSaveContext {
            yandere: yandere_core::pause_screen_script::PauseYandereState {
                talking: true,
                ..Default::default()
            },
            ..Default::default()
        },
        ..basic_update_context()
    };
    let commands = blocked.update(context, &mut random);
    assert!(!blocked.Show);
    assert!(!commands.contains(&Command::Invoke(PauseAction::StopAiming)));

    let mut early = configured_screen();
    let commands = early.update(
        PauseUpdateContext {
            map_show: true,
            ..basic_update_context()
        },
        &mut random,
    );
    assert!(commands.is_empty());
    assert_eq!(early.Speed, 1.0);
}

#[test]
fn update_shown_phone_handles_audio_wifi_time_and_eighties_colors() {
    let mut screen = shown_screen();
    screen.PlayedSoundEffect = false;
    screen.EggsChecked = false;
    screen.Eighties = true;
    let context = PauseUpdateContext {
        egg_positions: vec![
            None,
            Some(Vector3::new(0.0, 0.0, 3.0)),
            Some(Vector3::new(0.0, 0.0, 7.0)),
        ],
        ..basic_update_context()
    };
    let mut random = || 1.0;
    let commands = screen.update(context, &mut random);

    assert!(screen.PlayedSoundEffect);
    assert!(screen.Showing);
    assert!(screen.EggsChecked);
    assert!(screen.InMainMenu);
    assert!(commands.contains(&Command::PlayClip(PauseAudioClip::TakeOutPhone)));
    assert!(commands.contains(&Command::SetSpriteName {
        target: Target::Wifi,
        name: "5Bars".into(),
    }));
    assert!(commands.contains(&Command::SetTimeScale(0.0)));
    assert!(commands.contains(&Command::SetEnabled {
        target: Target::RpgCamera,
        enabled: false,
    }));
    assert!(commands.contains(&Command::PlayClip(PauseAudioClip::MenuBack)));
    assert!(commands.contains(&Command::SetColor {
        target: Target::EightiesPhoneIcon(1),
        value: Color::WHITE,
    }));
}

#[test]
fn update_dispatches_all_eighteen_main_menu_selections() {
    for selected in 1..=18 {
        let mut screen = shown_screen();
        screen.Selected = selected;
        let mut context = basic_update_context();
        context.input.a_down = true;
        context.input_device_type = 1;
        context.sony_gamepad = true;
        context.armed_animation_count = 4;
        let mut random = || 1.0;
        let commands = screen.update(context, &mut random);
        assert!(screen.PressedA, "selection {selected}");

        let expected: &[Command] = match selected {
            1 => &[
                Command::SetActive {
                    target: Target::LoadingScreen,
                    active: true,
                },
                Command::Invoke(PauseAction::PhotoGalleryGetPhotos),
            ],
            2 => &[
                Command::SetActive {
                    target: Target::TaskList,
                    active: true,
                },
                Command::Invoke(PauseAction::TaskListUpdateInfo),
            ],
            3 => &[
                Command::SetActive {
                    target: Target::PassTime,
                    active: true,
                },
                Command::Invoke(PauseAction::PassTimeGetCurrentTime),
                Command::Invoke(PauseAction::ResetArmedAnimationWeights(4)),
            ],
            4 => &[
                Command::SetActive {
                    target: Target::Stats,
                    active: true,
                },
                Command::Invoke(PauseAction::StatsUpdate),
            ],
            5 => &[
                Command::SetActive {
                    target: Target::FavorMenu,
                    active: true,
                },
                Command::Invoke(PauseAction::PlayFavorMenuAudio),
            ],
            6 => &[
                Command::SetActive {
                    target: Target::StudentInfoMenu,
                    active: true,
                },
                Command::Invoke(PauseAction::StudentInfoUpdatePortraits),
                Command::Invoke(PauseAction::StudentInfoUpdateHighlight),
            ],
            7 => &[
                Command::Invoke(PauseAction::SaveLoadMode {
                    loading: true,
                    saving: false,
                }),
                Command::Invoke(PauseAction::SaveLoadResetGrid),
                Command::Invoke(PauseAction::SaveLoadGetThumbnails),
                Command::SetText {
                    target: Target::SaveLoadHeader,
                    text: "Load Data".into(),
                },
            ],
            8 => &[
                Command::SetActive {
                    target: Target::NewSettings,
                    active: true,
                },
                Command::Invoke(PauseAction::SettingsUpdateLabels),
            ],
            9 => &[
                Command::Invoke(PauseAction::SaveLoadMode {
                    loading: false,
                    saving: true,
                }),
                Command::Invoke(PauseAction::SaveLoadResetGrid),
                Command::SetText {
                    target: Target::SaveLoadHeader,
                    text: "Save Data".into(),
                },
            ],
            10 => &[
                Command::SetActive {
                    target: Target::AudioMenu,
                    active: true,
                },
                Command::Invoke(PauseAction::AudioMenuUpdateText),
            ],
            11 => &[
                Command::SetActive {
                    target: Target::Tutorials,
                    active: true,
                },
                Command::Invoke(PauseAction::TutorialUpdateInfo),
            ],
            12 => &[
                Command::SetActive {
                    target: Target::ControlMenu,
                    active: true,
                },
                Command::SetActive {
                    target: Target::GamepadSony,
                    active: true,
                },
            ],
            13 => &[
                Command::SetActive {
                    target: Target::InventoryMenu,
                    active: true,
                },
                Command::Invoke(PauseAction::InventoryUpdateLabels),
            ],
            14 => &[
                Command::SetText {
                    target: Target::QuitLabel,
                    text: "Do you wish to return to the main menu?".into(),
                },
                Command::SetActive {
                    target: Target::HomeButton,
                    active: false,
                },
            ],
            15 => &[
                Command::SetText {
                    target: Target::QuitLabel,
                    text: "Do you wish to restart the day?".into(),
                },
                Command::SetText {
                    target: Target::YesLabel,
                    text: "Yes, at school".into(),
                },
            ],
            16 => &[
                Command::SetActive {
                    target: Target::YouTubeChatMenu,
                    active: true,
                },
                Command::SetCursor {
                    locked: false,
                    visible: true,
                },
            ],
            17 => &[
                Command::SetActive {
                    target: Target::Schedule,
                    active: true,
                },
                Command::Invoke(PauseAction::ScheduleStart),
            ],
            18 => &[
                Command::SetActive {
                    target: Target::SocialMedia,
                    active: true,
                },
                Command::Invoke(PauseAction::SocialMediaReset),
                Command::Invoke(PauseAction::SocialMediaUpdateHighlight),
            ],
            _ => unreachable!(),
        };
        for command in expected {
            assert!(
                commands.contains(command),
                "selection {selected} lacked {command:?}"
            );
        }
        if selected == 12 {
            assert!(screen.ViewingControlMenu);
            assert!(screen.Sideways);
        }
        if selected == 14 {
            assert!(screen.Quitting);
            assert!(!screen.ResettingDay);
        }
        if selected == 15 {
            assert!(screen.Quitting);
            assert!(screen.ResettingDay);
        }
    }
}

#[test]
fn random_pitch_is_not_evaluated_when_selection_does_not_change() {
    let mut screen = configured_screen();
    screen.Selected = 5;
    let mut calls = 0;
    let mut random = || {
        calls += 1;
        1.0
    };
    let commands = screen.start(
        PauseStartContext {
            active_scene: "SchoolScene".into(),
            ..Default::default()
        },
        &mut random,
    );
    assert_eq!(screen.Selected, 5);
    assert_eq!(calls, 0);
    assert!(!commands.contains(&Command::PlayClip(PauseAudioClip::MenuSelect)));
}

#[test]
fn update_pass_time_confirm_and_cancel_follow_cil() {
    let mut screen = shown_screen();
    let context = PauseUpdateContext {
        main_menu_active: false,
        pass_time_active: true,
        pass_time_target_time: 720,
        input: PauseInput {
            a_down: true,
            ..Default::default()
        },
        save: PauseSaveContext {
            yandere: yandere_core::pause_screen_script::PauseYandereState {
                pick_up_present: true,
                ..Default::default()
            },
            ..Default::default()
        },
        ..basic_update_context()
    };
    let mut random = || 1.0;
    let commands = screen.update(context, &mut random);
    assert!(!screen.Show);
    for expected in [
        Command::Invoke(PauseAction::DropHeldItem),
        Command::Invoke(PauseAction::UnequipYandere),
        Command::Invoke(PauseAction::SetClockTimeSkip { target_time: 720.0 }),
        Command::Invoke(PauseAction::ResetYandereEffects),
        Command::SetTimeScale(1.0),
        Command::SetActive {
            target: Target::YanderePhone,
            active: true,
        },
        Command::SetText {
            target: Target::PromptLabel(0),
            text: "Minigame".into(),
        },
    ] {
        assert!(commands.contains(&expected), "missing {expected:?}");
    }

    let mut screen = shown_screen();
    let commands = screen.update(
        PauseUpdateContext {
            main_menu_active: false,
            pass_time_active: true,
            input: PauseInput {
                b_down: true,
                ..Default::default()
            },
            ..basic_update_context()
        },
        &mut random,
    );
    assert!(screen.Show);
    assert!(commands.contains(&Command::SetActive {
        target: Target::MainMenu,
        active: true,
    }));
    assert!(commands.contains(&Command::SetActive {
        target: Target::PassTime,
        active: false,
    }));
    assert!(
        !commands.contains(&Command::Invoke(PauseAction::SetClockTimeSkip {
            target_time: 0.0,
        }))
    );
}

#[test]
fn update_control_menu_refreshes_device_and_backs_out() {
    let mut screen = shown_screen();
    screen.ViewingControlMenu = true;
    screen.Sideways = true;
    let mut random = || 1.0;
    let commands = screen.update(
        PauseUpdateContext {
            main_menu_active: false,
            input_device_type: 2,
            input: PauseInput {
                b_down: true,
                ..Default::default()
            },
            ..basic_update_context()
        },
        &mut random,
    );
    assert!(!screen.ViewingControlMenu);
    assert!(!screen.Sideways);
    for expected in [
        Command::SetActive {
            target: Target::Keyboard,
            active: true,
        },
        Command::SetActive {
            target: Target::ControlMenu,
            active: false,
        },
        Command::SetActive {
            target: Target::MainMenu,
            active: true,
        },
        Command::SetPromptBarVisible(false),
    ] {
        if expected != Command::SetPromptBarVisible(false) {
            assert!(commands.contains(&expected), "missing {expected:?}");
        }
    }
}

#[test]
fn update_quit_routes_cover_restart_title_home_and_cancel() {
    let mut random = || 1.0;
    for (resetting, scene) in [(true, "LoadingScene"), (false, "NewTitleScene")] {
        let mut screen = shown_screen();
        screen.Quitting = true;
        screen.ResettingDay = resetting;
        let commands = screen.update(
            PauseUpdateContext {
                main_menu_active: false,
                input: PauseInput {
                    a_down: true,
                    ..Default::default()
                },
                ..basic_update_context()
            },
            &mut random,
        );
        assert!(commands.contains(&Command::LoadScene(scene.into())));
        if !resetting {
            assert!(commands.contains(&Command::Invoke(PauseAction::SetAlphabetMode(false))));
        }
    }

    let mut screen = shown_screen();
    screen.Quitting = true;
    screen.ResettingDay = true;
    let commands = screen.update(
        PauseUpdateContext {
            main_menu_active: false,
            student_slave: 12,
            input: PauseInput {
                x_down: true,
                ..Default::default()
            },
            ..basic_update_context()
        },
        &mut random,
    );
    for expected in [
        Command::Invoke(PauseAction::SetStudentKidnapped {
            student_id: 12,
            kidnapped: 1,
        }),
        Command::Invoke(PauseAction::SetPrisonerChosen(0)),
        Command::Invoke(PauseAction::SetStudentSlave(0)),
        Command::Invoke(PauseAction::SetLateForSchool(false)),
        Command::Invoke(PauseAction::SetNight(false)),
        Command::Invoke(PauseAction::SetYandereSanity(100.0)),
        Command::Invoke(PauseAction::UpdateChroma(0.0)),
        Command::LoadScene("HomeScene".into()),
    ] {
        assert!(commands.contains(&expected), "missing {expected:?}");
    }

    let mut screen = shown_screen();
    screen.Quitting = true;
    screen.ResettingDay = true;
    let commands = screen.update(
        PauseUpdateContext {
            main_menu_active: false,
            previous_prisoner: 8,
            previous_sanity: 33,
            student_zero_sanity: 100,
            input: PauseInput {
                x_down: true,
                ..Default::default()
            },
            ..basic_update_context()
        },
        &mut random,
    );
    assert!(
        commands.contains(&Command::Invoke(PauseAction::SetStudentSanity {
            student_id: 8,
            sanity: 33,
        }))
    );
    assert!(commands.contains(&Command::Invoke(PauseAction::SetPreviousPrisoner(0))));
    assert!(commands.contains(&Command::Invoke(PauseAction::SetPreviousSanity(0))));

    let mut screen = shown_screen();
    screen.Quitting = true;
    screen.BypassPhone = true;
    let commands = screen.update(
        PauseUpdateContext {
            main_menu_active: false,
            input: PauseInput {
                b_down: true,
                ..Default::default()
            },
            ..basic_update_context()
        },
        &mut random,
    );
    assert!(!screen.Quitting);
    assert!(!screen.Show);
    assert!(screen.CorrectingTime);
    assert!(commands.contains(&Command::SetLocalPosition {
        target: Target::Root,
        value: Vector3::new(1351.0, 0.0, 0.0),
    }));
    assert!(commands.contains(&Command::SetLocalScale {
        target: Target::PromptParent,
        value: Vector3::new(1.0, 1.0, 1.0),
    }));
}

#[test]
fn update_presentation_modes_use_exact_cil_targets() {
    let cases: Vec<(
        fn(&mut PauseScreenScript, &mut PauseUpdateContext),
        Vector3,
        Vector3,
        Option<f32>,
    )> = vec![
        (
            |screen, _| screen.ShowMissionModeDetails = true,
            Vector3::new(0.0, 1200.0, 0.0),
            Vector3::new(1.0, 1.0, 1.0),
            Some(0.0),
        ),
        (
            |screen, _| screen.Quitting = true,
            Vector3::new(0.0, -1200.0, 0.0),
            Vector3::new(1.0, 1.0, 1.0),
            None,
        ),
        (
            |screen, _| screen.Sideways = true,
            Vector3::new(0.0, 35.0, 0.0),
            Vector3::new(1.7799999713897705, 1.7799999713897705, 1.7799999713897705),
            Some(90.0),
        ),
        (
            |screen, _| {
                screen.Zoom = true;
                screen.Focus = 2;
            },
            Vector3::new(0.0, 675.0, 0.0),
            Vector3::new(2.0, 2.0, 2.0),
            Some(0.0),
        ),
        (
            |_, context| context.new_settings_active = true,
            Vector3::new(1320.0, 49.0, 0.0),
            Vector3::new(0.9150000214576721, 0.9150000214576721, 0.9150000214576721),
            Some(0.0),
        ),
    ];
    let mut random = || 1.0;
    for (configure, position, scale, euler_z) in cases {
        let mut screen = shown_screen();
        let mut context = basic_update_context();
        configure(&mut screen, &mut context);
        let commands = screen.update(context, &mut random);
        assert!(commands.contains(&Command::SetLocalPosition {
            target: Target::Root,
            value: position,
        }));
        assert!(commands.contains(&Command::SetLocalScale {
            target: Target::Root,
            value: scale,
        }));
        if let Some(z) = euler_z {
            assert!(commands.contains(&Command::SetLocalEulerAngles {
                target: Target::Root,
                value: Vector3::new(0.0, 0.0, z),
            }));
        }
    }
}
