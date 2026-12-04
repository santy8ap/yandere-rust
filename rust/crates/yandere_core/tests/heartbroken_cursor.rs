use yandere_core::heartbroken_cursor::{
    CursorCommand, HeartbrokenCursorScript, ResetWeekContext, StartContext, UpdateContext,
};
use yandere_core::math::Vector3;

#[test]
fn constructor_matches_original_defaults() {
    let cursor = HeartbrokenCursorScript::new();

    assert_eq!(cursor.Selected, 1);
    assert_eq!(cursor.Options, 5);
}

#[test]
fn struct_preserves_all_fifty_two_original_fields() {
    let cursor = HeartbrokenCursorScript::new();
    let serialized = serde_json::to_value(&cursor).unwrap();

    assert_eq!(serialized.as_object().unwrap().len(), 52);
    assert!(cursor.Heartbroken.is_none());
    assert!(cursor.Cracks.is_empty());
    assert!(!cursor.LoveSick);
    assert!(!cursor.SnapSequence);
    assert_eq!(cursor.CracksSpawned, 0);
    assert_eq!(cursor.SnapTimer, 0.0);
}

#[test]
fn start_restores_time_and_emits_original_cleanup_commands() {
    let commands = HeartbrokenCursorScript::new().start(StartContext {
        student_manager_present: true,
        weapon_types: [Some(1), Some(2)],
        most_recent_slot: 7,
    });

    assert_eq!(
        commands,
        vec![
            CursorCommand::SetTimeScale(1.0),
            CursorCommand::SetContinueAlpha(0.0),
            CursorCommand::SetJukeboxActive(false),
            CursorCommand::DropWeapon { slot: 1 },
            CursorCommand::SetJournalistActive(false),
            CursorCommand::Log(
                "Here, at the Heartbroken screen, GameGlobals.MostRecentSlot is: 7".into(),
            ),
        ]
    );
}

#[test]
fn update_lerps_cursor_toward_the_selected_row() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 2;

    let commands = cursor.update(UpdateContext {
        delta_time: 0.1,
        cursor_position: Vector3::new(4.0, 0.0, 3.0),
        ..UpdateContext::default()
    });

    assert!(
        commands.contains(&CursorCommand::SetCursorLocalPosition(Vector3::new(
            4.0, 155.0, 3.0
        ),))
    );
}

#[test]
fn fifth_option_fades_out_game_over_music() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 5;

    let commands = cursor.update(UpdateContext {
        delta_time: 0.2,
        game_over_music_volume: 0.6,
        ..UpdateContext::default()
    });

    assert!(commands.contains(&CursorCommand::SetGameOverMusicVolume(0.5)));
}

#[test]
fn fifth_option_spawns_one_crack_with_injected_randomness() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 5;
    cursor.Cracks = (0..=17).collect();

    let commands = cursor.update(UpdateContext {
        confirm: true,
        cursor_position: Vector3::new(-250.0, 5.0, 0.0),
        heartbroken_near_clip: 0.3,
        random_crack_sound: 2,
        random_crack_object: 1,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.CracksSpawned, 1);
    assert_eq!(cursor.TwitchID, 1);
    assert_eq!(cursor.RandomCrack, 2);
    assert_eq!(cursor.LastRandomCrack, 2);
    assert!(!cursor.SnapSequence);
    assert!(commands.contains(&CursorCommand::SetYandereLayer(5)));
    assert!(commands.contains(&CursorCommand::PlayCrackSound(2)));
    assert!(commands.contains(&CursorCommand::PlaySnapTwitch {
        twitch_id: 1,
        cross_fade: true,
    }));
    assert!(commands.contains(&CursorCommand::SetCrackActive {
        index: 1,
        active: true,
    }));
    assert!(commands.contains(&CursorCommand::SnapSomeStudents));
    assert!(commands.contains(&CursorCommand::OpenSomeDoors));
}

#[test]
fn seventeenth_crack_arms_snap_on_the_next_confirmation() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 5;
    cursor.CracksSpawned = 16;
    cursor.TwitchID = 5;
    cursor.Cracks = (0..=17).collect();

    cursor.update(UpdateContext {
        confirm: true,
        cursor_position: Vector3::new(-250.0, 5.0, 0.0),
        random_crack_sound: 1,
        random_crack_object: 2,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.CracksSpawned, 17);
    assert_eq!(cursor.TwitchID, 0);
    assert!(!cursor.SnapSequence);

    let commands = cursor.update(UpdateContext {
        delta_time: 0.5,
        confirm: true,
        cursor_position: Vector3::new(-250.0, 5.0, 0.0),
        ..UpdateContext::default()
    });

    assert_eq!(cursor.CracksSpawned, 0);
    assert!(cursor.SnapSequence);
    assert_eq!(cursor.SnapTimer, 0.5);
    assert!(commands.contains(&CursorCommand::BeginSnapSequence));
    assert!(commands.contains(&CursorCommand::PlayGlassShatter));
    assert!(commands.contains(&CursorCommand::DarkenAllStudents));
    assert!(commands.contains(&CursorCommand::SetTimeScale(0.5)));
    assert!(commands.contains(&CursorCommand::SetCrackActive {
        index: 1,
        active: false,
    }));
}

#[test]
fn snap_between_two_and_nine_advances_camera_phase() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.SnapSequence = true;
    cursor.SnapTimer = 2.0;
    cursor.Speed = 1.0;

    let commands = cursor.update(UpdateContext {
        delta_time: 1.0,
        my_label_alpha: 0.0,
        audio_is_reverse_hit: false,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.SnapTimer, 3.0);
    assert_eq!(cursor.Speed, 1.5);
    assert!(commands.contains(&CursorCommand::PlayReverseHit));
    assert!(commands.contains(&CursorCommand::SetTimeScale(1.0)));
    assert!(commands.contains(&CursorCommand::AdvanceSnapCameraAndFilters { speed: 1.5 }));
}

#[test]
fn snap_after_nine_disables_cursor_and_returns_control() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.SnapSequence = true;
    cursor.SnapTimer = 9.0;
    cursor.Speed = 4.0;

    let commands = cursor.update(UpdateContext {
        delta_time: 0.5,
        audio_is_reverse_hit: true,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.SnapTimer, 9.5);
    assert_eq!(cursor.Speed, 4.0);
    assert!(cursor.SnapSequence);
    assert!(commands.contains(&CursorCommand::FinishSnapSequence));
    assert!(commands.contains(&CursorCommand::PlaySnapStatic));
    assert!(commands.contains(&CursorCommand::PlaySnapMusic));
    assert!(commands.contains(&CursorCommand::SetCursorEnabled(false)));
    assert!(commands.contains(&CursorCommand::StopMyAudio));
    assert!(commands.contains(&CursorCommand::Log(
        "The player now has control over Yandere-chan again.".into()
    )));
    assert!(!commands.contains(&CursorCommand::AdvanceSnapCameraAndFilters { speed: 4.0 }));
}

#[test]
fn never_snap_resets_all_cracks_at_sixteen() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 5;
    cursor.NeverSnap = true;
    cursor.CracksSpawned = 15;
    cursor.Cracks = (0..=17).collect();

    let commands = cursor.update(UpdateContext {
        confirm: true,
        cursor_position: Vector3::new(-250.0, 5.0, 0.0),
        random_crack_sound: 1,
        random_crack_object: 16,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.CracksSpawned, 0);
    assert!(!cursor.SnapSequence);
    assert!(commands.contains(&CursorCommand::SetCrackActive {
        index: 16,
        active: false,
    }));
    assert!(commands.contains(&CursorCommand::SetCrackActive {
        index: 1,
        active: false,
    }));
    assert!(commands.contains(&CursorCommand::SnapSomeStudents));
    assert!(commands.contains(&CursorCommand::OpenSomeDoors));
}

#[test]
fn fade_out_suppresses_snap_timer() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 4;
    cursor.FadeOut = true;
    cursor.SnapSequence = true;
    cursor.SnapTimer = 4.0;
    cursor.Speed = 1.0;

    let commands = cursor.update(UpdateContext {
        delta_time: 1.0,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.SnapTimer, 4.0);
    assert_eq!(cursor.Speed, 1.0);
    assert!(!commands.contains(&CursorCommand::AdvanceSnapCameraAndFilters { speed: 1.5 }));
}

#[test]
fn confirming_first_option_starts_fade_out() {
    let mut cursor = HeartbrokenCursorScript::new();

    let commands = cursor.update(UpdateContext {
        confirm: true,
        cursor_position: Vector3::new(-250.0, 205.0, 0.0),
        ..UpdateContext::default()
    });

    assert!(cursor.Nudge);
    assert!(cursor.FadeOut);
    assert!(commands.contains(&CursorCommand::PlaySelectSound));
    assert!(
        commands.contains(&CursorCommand::SetDarknessLocalPosition(Vector3::new(
            0.0, 0.0, -99.0
        ),))
    );
}

#[test]
fn confirming_fourth_option_starts_fade_out() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 4;

    cursor.update(UpdateContext {
        confirm: true,
        ..UpdateContext::default()
    });

    assert!(cursor.FadeOut);
}

#[test]
fn second_option_requires_a_fully_visible_widget() {
    let mut visible = HeartbrokenCursorScript::new();
    visible.Selected = 2;
    visible.update(UpdateContext {
        confirm: true,
        second_option_alpha: 1.0,
        ..UpdateContext::default()
    });

    let mut hidden = HeartbrokenCursorScript::new();
    hidden.Selected = 2;
    hidden.update(UpdateContext {
        confirm: true,
        second_option_alpha: 0.99,
        ..UpdateContext::default()
    });

    assert!(visible.FadeOut);
    assert!(!hidden.FadeOut);
}

#[test]
fn third_option_requires_an_existing_save_slot() {
    let mut with_save = HeartbrokenCursorScript::new();
    with_save.Selected = 3;
    with_save.update(UpdateContext {
        confirm: true,
        most_recent_slot: 1,
        ..UpdateContext::default()
    });

    let mut without_save = HeartbrokenCursorScript::new();
    without_save.Selected = 3;
    without_save.update(UpdateContext {
        confirm: true,
        most_recent_slot: 0,
        ..UpdateContext::default()
    });

    assert!(with_save.FadeOut);
    assert!(!without_save.FadeOut);
}

#[test]
fn nudge_moves_right_and_stops_at_minus_225() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Nudge = true;

    let commands = cursor.update(UpdateContext {
        delta_time: 1.0,
        cursor_position: Vector3::new(-224.0, 205.0, 0.0),
        ..UpdateContext::default()
    });

    assert!(!cursor.Nudge);
    assert_eq!(
        commands.last(),
        Some(&CursorCommand::SetCursorLocalPosition(Vector3::new(
            -225.0, 205.0, 0.0,
        )))
    );
}

#[test]
fn completed_fade_out_routes_fourth_option_to_title() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.Selected = 4;
    cursor.FadeOut = true;

    let commands = cursor.update(UpdateContext {
        delta_time: 0.2,
        heartbroken_volume: 0.8,
        darkness_alpha: 0.9,
        ..UpdateContext::default()
    });

    assert!(commands.contains(&CursorCommand::SetHeartbrokenVolume(0.6)));
    assert!(commands.contains(&CursorCommand::SetDarknessAlpha(1.1)));
    assert!(commands.contains(&CursorCommand::LoadScene("NewTitleScene".into())));
}

#[test]
fn first_option_clears_dying_students_before_loading() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.FadeOut = true;

    let commands = cursor.update(UpdateContext {
        darkness_alpha: 1.0,
        npcs_total: 3,
        dying_students: vec![true, false, true],
        ..UpdateContext::default()
    });

    assert!(commands.contains(&CursorCommand::SetStudentDying {
        student_id: 0,
        dying: false,
    }));
    assert!(commands.contains(&CursorCommand::SetStudentDying {
        student_id: 2,
        dying: false,
    }));
    assert!(commands.contains(&CursorCommand::LoadScene("LoadingScene".into())));
}

#[test]
fn second_fade_route_honors_reload_scene() {
    let mut reload = HeartbrokenCursorScript::new();
    reload.Selected = 2;
    reload.FadeOut = true;
    reload.ReloadScene = true;
    let reload_commands = reload.update(UpdateContext {
        darkness_alpha: 1.0,
        ..UpdateContext::default()
    });
    assert!(reload_commands.contains(&CursorCommand::LoadScene("HomeScene".into())));

    let mut reset = HeartbrokenCursorScript::new();
    reset.Selected = 2;
    reset.FadeOut = true;
    let reset_commands = reset.update(UpdateContext {
        darkness_alpha: 1.0,
        reset_week: ResetWeekContext {
            profile: 4,
            week: 3,
            female_uniform: 2,
            male_uniform: 6,
            save_exists: true,
        },
        ..UpdateContext::default()
    });
    assert!(reset_commands.contains(&CursorCommand::LoadSaveData {
        profile: 4,
        slot: 11,
    }));
    assert!(reset_commands.contains(&CursorCommand::SetStudentDead {
        student_id: 13,
        dead: false,
    }));
    assert!(reset_commands.contains(&CursorCommand::SetFemaleUniform(2)));
    assert!(reset_commands.contains(&CursorCommand::SetMaleUniform(6)));
    assert!(reset_commands.contains(&CursorCommand::LoadScene("CalendarScene".into())));
}

#[test]
fn third_fade_route_loads_save_or_returns_to_title() {
    let mut load = HeartbrokenCursorScript::new();
    load.Selected = 3;
    load.FadeOut = true;
    let commands = load.update(UpdateContext {
        darkness_alpha: 1.0,
        profile: 4,
        most_recent_slot: 9,
        npcs_total: 2,
        dying_students: vec![false, true],
        gardening_closed_before: false,
        gardening_closed_after: true,
        ..UpdateContext::default()
    });

    assert!(commands.contains(&CursorCommand::SetPlayerPref {
        key: "LoadingSave".into(),
        value: 1,
    }));
    assert!(commands.contains(&CursorCommand::SetPlayerPref {
        key: "SaveSlot".into(),
        value: 9,
    }));
    assert!(commands.contains(&CursorCommand::LoadSavePrefs {
        profile: 4,
        slot: 9,
    }));
    assert!(commands.contains(&CursorCommand::Log(
        "Before loading, ClubGlobals.GetClubClosed(ClubType.Gardening) was: False".into()
    )));
    assert!(commands.contains(&CursorCommand::Log(
        "After loading, ClubGlobals.GetClubClosed(ClubType.Gardening) is: True".into()
    )));
    assert!(commands.contains(&CursorCommand::SetStudentDying {
        student_id: 1,
        dying: false,
    }));
    assert!(commands.contains(&CursorCommand::LoadScene("LoadingScene".into())));

    let mut mission = HeartbrokenCursorScript::new();
    mission.Selected = 3;
    mission.FadeOut = true;
    mission.BefriendBetrayMission = true;
    let mission_commands = mission.update(UpdateContext {
        darkness_alpha: 1.0,
        ..UpdateContext::default()
    });
    assert!(mission_commands.contains(&CursorCommand::LoadScene("NewTitleScene".into())));
    assert!(!mission_commands.contains(&CursorCommand::SetPlayerPref {
        key: "LoadingSave".into(),
        value: 1,
    }));
}

#[test]
fn first_option_can_reload_the_current_scene() {
    let mut cursor = HeartbrokenCursorScript::new();
    cursor.FadeOut = true;
    cursor.ReloadScene = true;

    let commands = cursor.update(UpdateContext {
        darkness_alpha: 1.0,
        loaded_level: 42,
        ..UpdateContext::default()
    });

    assert!(commands.contains(&CursorCommand::SetDebug(false)));
    assert!(commands.contains(&CursorCommand::LoadSceneByIndex(42)));
    assert!(!commands.contains(&CursorCommand::LoadScene("LoadingScene".into())));
}

#[test]
fn tapped_down_advances_selection_and_plays_move_sound() {
    let mut cursor = HeartbrokenCursorScript::new();

    let commands = cursor.update(UpdateContext {
        tapped_down: true,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.Selected, 2);
    assert!(commands.contains(&CursorCommand::PlayMoveSound));
}

#[test]
fn tapped_up_wraps_from_first_to_last_option() {
    let mut cursor = HeartbrokenCursorScript::new();

    let commands = cursor.update(UpdateContext {
        tapped_up: true,
        ..UpdateContext::default()
    });

    assert_eq!(cursor.Selected, 5);
    assert!(commands.contains(&CursorCommand::PlayMoveSound));
}

#[test]
fn reset_week_loads_slot_eleven_and_restores_uniforms() {
    let commands = HeartbrokenCursorScript::new().reset_week(ResetWeekContext {
        profile: 3,
        week: 2,
        female_uniform: 4,
        male_uniform: 5,
        save_exists: true,
    });

    assert_eq!(
        commands,
        vec![
            CursorCommand::LoadSaveData {
                profile: 3,
                slot: 11
            },
            CursorCommand::LoadSavePrefs {
                profile: 3,
                slot: 11
            },
            CursorCommand::Log("Successfully loaded the save in Slot #11".into()),
            CursorCommand::SetStudentDead {
                student_id: 12,
                dead: false,
            },
            CursorCommand::SetStudentDying {
                student_id: 12,
                dying: false,
            },
            CursorCommand::SetFemaleUniform(4),
            CursorCommand::SetMaleUniform(5),
            CursorCommand::LoadScene("CalendarScene".into()),
        ]
    );
}
