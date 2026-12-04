use yandere_core::math::{Quaternion, Vector3};
use yandere_core::snapped_yandere_script::{
    SnappedAnimationSnapshot, SnappedAttackContext, SnappedAttackFrameContext,
    SnappedCanMoveContext, SnappedCommand, SnappedKillContext, SnappedKillFrameContext,
    SnappedMovementContext, SnappedStartContext, SnappedTeleportContext, SnappedUpdateContext,
    SnappedWeaponPickup, SnappedYandereScript,
};

fn assert_move_close(commands: &[SnappedCommand], expected: Vector3) {
    let epsilon = 0.000_001;
    assert!(commands.iter().any(|command| match command {
        SnappedCommand::MoveController(actual) => {
            (actual.x - expected.x).abs() < epsilon
                && (actual.y - expected.y).abs() < epsilon
                && (actual.z - expected.z).abs() < epsilon
        }
        _ => false,
    }));
}

fn animation(time: f32, length: f32, weight: f32) -> SnappedAnimationSnapshot {
    SnappedAnimationSnapshot {
        time,
        length,
        speed: 1.0,
        weight,
    }
}

#[test]
fn constructor_preserves_all_eighty_two_original_fields() {
    let snapped = SnappedYandereScript::new();
    let serialized = serde_json::to_value(&snapped).unwrap();

    assert_eq!(serialized.as_object().unwrap().len(), 82);
    assert!(!snapped.CanMove);
    assert!(!snapped.Armed);
    assert_eq!(snapped.AttackPhase, 0);
    assert!(snapped.AttackAnims.is_empty());
    assert!(snapped.Weapons.is_empty());
}

#[test]
fn start_sets_attack_speeds_and_removes_weapons_from_closed_clubs() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackAnims = (0..=5).map(|id| format!("attack_{id}")).collect();
    snapped.Weapons = vec![Some(99); 7];

    let commands = snapped.start(SnappedStartContext {
        club_1_closed: true,
        club_3_closed: true,
        club_4_closed: true,
    });

    for index in 1..=5 {
        assert!(commands.contains(&SnappedCommand::SetAttackAnimationSpeed { index, speed: 1.5 }));
    }
    assert!(commands.contains(&SnappedCommand::SetBackUpKnifeActive(true)));
    for removed in [0, 3, 5, 6] {
        assert_eq!(snapped.Weapons[removed], None);
    }
    for retained in [1, 2, 4] {
        assert_eq!(snapped.Weapons[retained], Some(99));
    }
}

#[test]
fn rotate_towards_target_slerps_with_scaled_delta_time() {
    let snapped = SnappedYandereScript::new();

    let SnappedCommand::SetRotation(rotation) = snapped.rotate_towards_target(
        Quaternion::IDENTITY,
        Quaternion::new(0.0, 1.0, 0.0, 0.0),
        0.05,
    ) else {
        panic!("expected rotation command");
    };

    assert!(rotation.x.abs() < 1e-6);
    assert!((rotation.y - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert!(rotation.z.abs() < 1e-6);
    assert!((rotation.w - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
}

#[test]
fn move_towards_target_uses_delta_position_and_scaled_delta_time() {
    let snapped = SnappedYandereScript::new();

    let command = snapped.move_towards_target(
        Vector3::new(1.0, 2.0, 3.0),
        Vector3::new(4.0, 6.0, 3.0),
        0.2,
    );

    assert_eq!(
        command,
        SnappedCommand::MoveController(Vector3::new(6.0, 8.0, 0.0))
    );
}

#[test]
fn update_movement_handles_camera_relative_walk_rotation_and_dash() {
    let mut snapped = SnappedYandereScript::new();
    snapped.IdleAnim = "idle".into();
    snapped.WalkAnim = "walk".into();

    let commands = snapped.update_movement(SnappedMovementContext {
        delta_time: 0.1,
        gravity: Vector3::new(0.0, -9.81, 0.0),
        vertical: 0.6,
        horizontal: 0.5,
        movement_forward: Vector3::new(0.0, 1.0, 1.0),
        current_euler: Vector3::new(1.0, 2.0, 3.0),
        input_device_type: 1,
        mouse_x: 0.25,
        xbox_joy_x: 0.5,
        sensitivity: 2,
        lb_pressed: true,
        random_pitch: 1.25,
    });

    assert_move_close(&commands, Vector3::new(0.05, 0.0, 0.06));
    assert_move_close(&commands, Vector3::new(2.0, 0.0, 2.4));
    assert!(commands.contains(&SnappedCommand::CrossFadeAnimation("walk".into())));
    assert!(commands.contains(&SnappedCommand::SetAnimationSpeed {
        animation: "walk".into(),
        speed: 1.0,
    }));
    assert!(commands.iter().any(|command| match command {
        SnappedCommand::SetEulerAngles(actual) => {
            (actual.x - 1.0).abs() < 0.000_001
                && (actual.y - 5.6).abs() < 0.000_001
                && (actual.z - 3.0).abs() < 0.000_001
        }
        _ => false,
    }));
    assert!(commands.contains(&SnappedCommand::SetGlitchEnabled {
        index: 1,
        enabled: true,
    }));
    assert_eq!(snapped.GlitchTimeLimit, 0.1);
}

#[test]
fn weapon_pickup_uses_last_near_active_weapon_then_activates_current_knife() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Weapons = vec![Some(1), Some(2)];
    snapped.HurryTimer = 5.0;
    let candidates = vec![
        Some(SnappedWeaponPickup {
            handle: 1,
            active: true,
            distance: 1.0,
        }),
        Some(SnappedWeaponPickup {
            handle: 2,
            active: true,
            distance: 1.0,
        }),
    ];

    let commands = snapped.update_weapon_pickup(&candidates, false);
    assert!(snapped.Armed);
    assert_eq!(snapped.Knife, Some(2));
    assert_eq!(snapped.HurryTimer, 0.0);
    assert!(commands.contains(&SnappedCommand::ResetWeaponPrompt { index: 0 }));
    assert!(commands.contains(&SnappedCommand::ResetWeaponPrompt { index: 1 }));

    let active = snapped.update_weapon_pickup(&[], false);
    assert_eq!(active, vec![SnappedCommand::SetKnifeActive(true)]);
}

#[test]
fn can_move_teleports_after_forty_seconds_and_still_updates_movement() {
    let mut snapped = SnappedYandereScript::new();
    snapped.CanMove = true;
    snapped.Armed = true;
    snapped.HurryTimer = 39.95;

    let commands = snapped.update_can_move(SnappedCanMoveContext {
        delta_time: 0.1,
        teleport: SnappedTeleportContext::default(),
        movement: SnappedMovementContext {
            delta_time: 0.1,
            ..SnappedMovementContext::default()
        },
        ..SnappedCanMoveContext::default()
    });

    assert_eq!(snapped.Teleports, 1);
    assert_eq!(snapped.HurryTimer, 0.0);
    assert!(
        commands.contains(&SnappedCommand::SetSelfPosition(Vector3::new(
            0.0, 0.0, 2.0,
        )))
    );
    assert!(
        commands
            .iter()
            .any(|command| matches!(command, SnappedCommand::MoveController(_)))
    );
}

#[test]
fn update_applies_sequential_time_scale_changes_and_always_updates_prompt() {
    let mut snapped = SnappedYandereScript::new();
    snapped.ListenTimer = 0.05;
    let mut unused_roll = || 1;

    let commands = snapped.update(
        SnappedUpdateContext {
            delta_time: 0.1,
            time_scale: 9.0,
            plus_pressed: true,
            minus_pressed: true,
            movement: SnappedMovementContext {
                input_device_type: 2,
                ..SnappedMovementContext::default()
            },
            ..SnappedUpdateContext::default()
        },
        &mut unused_roll,
    );

    let scales: Vec<_> = commands
        .iter()
        .filter_map(|command| match command {
            SnappedCommand::SetTimeScale(scale) => Some(*scale),
            _ => None,
        })
        .collect();
    assert_eq!(scales, vec![10.0, 9.0]);
    assert!(commands.contains(&SnappedCommand::SetSuicidePromptText("F".into())));
    assert!(commands.contains(&SnappedCommand::SetSuicideSpriteEnabled(false)));
    assert_eq!(snapped.ListenTimer, 0.0);
}

#[test]
fn expired_glitch_disables_filters_and_allows_blood_in_the_same_update() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Attacking = true;
    snapped.Armed = true;
    snapped.AttackID = 2;
    snapped.GlitchTimer = 0.2;
    snapped.GlitchTimeLimit = 0.1;
    let mut unused_roll = || 1;

    let commands = snapped.update(
        SnappedUpdateContext {
            delta_time: 0.1,
            glitch_1_enabled: true,
            attack_frame: SnappedAttackFrameContext {
                attack: animation(1.1, 2.0, 0.0),
                ..SnappedAttackFrameContext::default()
            },
            ..SnappedUpdateContext::default()
        },
        &mut unused_roll,
    );

    assert_eq!(snapped.GlitchTimer, 0.0);
    assert_eq!(snapped.BloodSpawned, 2);
    assert!(commands.contains(&SnappedCommand::SetGlitchEnabled {
        index: 1,
        enabled: false,
    }));
    assert!(
        commands.contains(&SnappedCommand::RestartAttackAfterGlitch {
            attack_id: 2,
            animation_speed: 1.1,
        })
    );
    assert!(commands.contains(&SnappedCommand::SpawnBloodEffect(Vector3::ZERO)));
    assert!(commands.contains(&SnappedCommand::SetSuicidePromptText(String::new())));
}

#[test]
fn killing_common_effects_update_audio_movement_and_camera_before_phase() {
    let mut snapped = SnappedYandereScript::new();
    snapped.KillingSenpai = true;
    snapped.Speed = 1.0;

    let commands = snapped.update_killing_senpai(SnappedKillFrameContext {
        phase: SnappedKillContext {
            delta_time: 0.1,
            ..SnappedKillContext::default()
        },
        compression_parasite: 1.0,
        distorted_distortion: 1.0,
        static_noise_volume: 1.0,
        static_fade: 1.0,
        jukebox_volume: 1.0,
        snap_static_volume: 1.0,
        snap_alpha: 1.0,
        snap_voice_volume: 1.0,
        target_position: Vector3::new(0.0, 0.0, 3.0),
        target_forward: Vector3::new(0.0, 0.0, 1.0),
        final_snap_position: Vector3::new(0.0, 0.0, 10.0),
        ..SnappedKillFrameContext::default()
    });

    assert_eq!(snapped.Speed, 1.1);
    assert!(commands.contains(&SnappedCommand::SetCompressionParasite(0.9)));
    assert!(commands.contains(&SnappedCommand::SetDistortedDistortion(0.9)));
    assert!(commands.contains(&SnappedCommand::SetStaticNoiseVolume(0.95)));
    assert!(commands.contains(&SnappedCommand::SetStaticFade(0.95)));
    assert!(commands.contains(&SnappedCommand::SetJukeboxVolume(0.95)));
    assert!(commands.contains(&SnappedCommand::SetSnapStaticVolume(0.99)));
    assert!(commands.contains(&SnappedCommand::SetSnapVoiceVolume(0.9)));
    assert!(commands.contains(&SnappedCommand::SetSnapAlpha(0.95)));
    assert!(commands.iter().any(|command| match command {
        SnappedCommand::SetSelfPosition(position) => (position.z - 0.1).abs() < 1e-6,
        _ => false,
    }));
    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, SnappedCommand::UpdateDOF(_)))
    );
}

#[test]
fn whisper_spawns_do_it_uses_updated_rumble_and_updates_dof() {
    let mut snapped = SnappedYandereScript::new();
    snapped.KillingSenpai = true;
    snapped.AttackPhase = 3;
    snapped.Whisper = true;
    snapped.WhisperTimer = 0.49;
    snapped.ImpatienceLimit = 100.0;

    let commands = snapped.update_killing_senpai(SnappedKillFrameContext {
        phase: SnappedKillContext {
            delta_time: 0.1,
            ..SnappedKillContext::default()
        },
        main_camera_position: Vector3::new(1.0, 2.0, 3.0),
        rumble_volume: 0.0,
        voice_index: 2,
        do_it_handle: 77,
        snap_parent_position: Vector3::new(4.0, 5.0, 6.0),
        do_it_position: Vector3::new(10.0, 20.0, 0.0),
        do_it_euler: Vector3::new(1.0, 2.0, 3.0),
        ..SnappedKillFrameContext::default()
    });

    assert_eq!(snapped.WhisperTimer, 0.0);
    assert_eq!(snapped.NewDoIt, Some(77));
    assert!((snapped.DOF - 0.0666666).abs() < 0.00001);
    assert!(commands.iter().any(|command| match command {
        SnappedCommand::PlayWhisperAtPoint { index, position } => {
            *index == 2
                && (position.x - 11.899).abs() < 1e-5
                && (position.y - 12.898).abs() < 1e-5
                && (position.z - 13.897).abs() < 1e-5
        }
        _ => false,
    }));
    assert!(commands.contains(&SnappedCommand::SpawnDoIt {
        handle: 77,
        parent_position: Vector3::new(4.0, 5.0, 6.0),
        local_position: Vector3::new(10.0, 20.0, 0.0),
        local_euler: Vector3::new(1.0, 2.0, 3.0),
    }));
    assert!(
        commands
            .iter()
            .any(|command| matches!(command, SnappedCommand::UpdateDOF(_)))
    );
}

#[test]
fn snap_kill_phases_zero_one_and_two_use_original_thresholds() {
    let mut snapped = SnappedYandereScript::new();
    let mut context = SnappedKillContext {
        snap_kill: animation(2.1, 10.0, 0.0),
        knife_position: Vector3::new(1.0, 2.0, 3.0),
        ..SnappedKillContext::default()
    };

    let first = snapped.update_attack_phase(context);
    assert_eq!(snapped.AttackPhase, 1);
    assert!(
        first.contains(&SnappedCommand::SpawnBloodEffect(Vector3::new(
            1.0, 2.0, 3.0
        ),))
    );

    context.snap_kill.time = 3.7;
    snapped.update_attack_phase(context);
    assert_eq!(snapped.AttackPhase, 2);

    context.snap_kill.time = 13.1;
    snapped.Speed = 5.0;
    let third = snapped.update_attack_phase(context);
    assert_eq!(snapped.AttackPhase, 3);
    assert!(snapped.Whisper);
    assert_eq!(snapped.Speed, 0.0);
    assert!(third.contains(&SnappedCommand::PlayStareAtKnife));
    assert!(third.contains(&SnappedCommand::PlayRumble));
}

#[test]
fn phase_three_tap_begins_suicide_animation_and_counts_tap() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackPhase = 3;
    snapped.ImpatienceLimit = 10.0;

    let commands = snapped.update_attack_phase(SnappedKillContext {
        delta_time: 0.1,
        stare: animation(0.0, 1.0, 1.0),
        x_pressed: true,
        suicide_prompt_alpha: 0.25,
        knife_local_euler: Vector3::new(1.0, 2.0, 3.0),
        ..SnappedKillContext::default()
    });

    assert_eq!(snapped.AttackPhase, 4);
    assert_eq!(snapped.Taps, 1);
    assert!(commands.contains(&SnappedCommand::BeginSuicideAnimation));
    assert!(commands.contains(&SnappedCommand::SetSuicidePromptAlpha(0.35)));
    assert!(commands.contains(&SnappedCommand::SetStareWeight(1.0)));
}

#[test]
fn phase_four_completion_resets_speed_anim_speed_and_target() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackPhase = 4;
    snapped.Target = 1.0;
    snapped.ImpatienceLimit = 100.0;

    snapped.update_attack_phase(SnappedKillContext {
        delta_time: 0.1,
        suicide: animation(2.0, 10.0, 1.0),
        ..SnappedKillContext::default()
    });

    assert_eq!(snapped.AttackPhase, 5);
    assert!(!snapped.SpeedUp);
    assert_eq!(snapped.AnimSpeed, 0.0);
    assert_eq!(snapped.Target, 2.0);
}

#[test]
fn phase_five_completion_stops_whisper_and_destroys_current_do_it() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackPhase = 5;
    snapped.Target = 3.7;
    snapped.Whisper = true;
    snapped.ImpatienceLimit = 100.0;

    let commands = snapped.update_attack_phase(SnappedKillContext {
        delta_time: 0.1,
        suicide: animation(3.7, 10.0, 1.0),
        ..SnappedKillContext::default()
    });

    assert_eq!(snapped.AttackPhase, 6);
    assert!(!snapped.Whisper);
    assert!(commands.contains(&SnappedCommand::SetSuicideSpeed(1.0)));
    assert!(commands.contains(&SnappedCommand::SetSuicidePromptAlpha(0.0)));
    assert!(commands.contains(&SnappedCommand::SetRumbleVolume(0.0)));
    assert!(commands.contains(&SnappedCommand::DestroyNewDoIt));
}

#[test]
fn phase_six_and_default_reach_stab_blood_camera_and_loading_scene() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackPhase = 6;
    let mut context = SnappedKillContext {
        suicide: animation(4.0, 10.0, 1.0),
        knife_position: Vector3::new(1.0, 2.0, 3.0),
        ..SnappedKillContext::default()
    };

    let stab = snapped.update_attack_phase(context);
    assert_eq!(snapped.AttackPhase, 7);
    assert!(
        stab.contains(&SnappedCommand::SpawnStabBloodEffect(Vector3::new(
            1.0, 2.0, 3.0
        ),))
    );

    context.suicide.time = 10.0;
    let finished = snapped.update_attack_phase(context);
    assert!(finished.contains(&SnappedCommand::SetListenerEnabled(false)));
    assert!(finished.contains(&SnappedCommand::DetachMainCamera));
    assert!(
        finished.contains(&SnappedCommand::SetMainCameraWorldPosition(Vector3::new(
            0.0, 2025.0, -11.0
        ),))
    );
    assert!(finished.contains(&SnappedCommand::SetPlayerPref {
        key: "SNAP".into(),
        value: 1,
    }));
    assert!(finished.contains(&SnappedCommand::SetPlayerPref {
        key: "a".into(),
        value: 1,
    }));
    assert_eq!(
        finished.last(),
        Some(&SnappedCommand::LoadScene("LoadingScene".into()))
    );
}

#[test]
fn finished_attack_series_restores_camera_ragdoll_and_movement() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Attacking = true;
    snapped.Attacks = 5;
    snapped.AttackID = 1;
    snapped.AttacksUsed = vec![true; 6];
    let mut unused_roll = || 1;

    let commands = snapped.update_attacking(
        SnappedAttackFrameContext {
            attack: SnappedAnimationSnapshot {
                time: 2.0,
                length: 2.0,
                speed: 1.0,
                ..SnappedAnimationSnapshot::default()
            },
            ..SnappedAttackFrameContext::default()
        },
        &mut unused_roll,
        SnappedAttackContext::default(),
    );

    assert!(!snapped.Attacking);
    assert!(snapped.CanMove);
    assert_eq!(snapped.Attacks, 0);
    assert!(snapped.AttacksUsed[0]);
    assert!(snapped.AttacksUsed[1..=5].iter().all(|used| !used));
    assert_eq!(snapped.GlitchTimeLimit, 0.5);
    assert!(commands.contains(&SnappedCommand::SetMainCameraParentToSelf));
    assert!(
        commands.contains(&SnappedCommand::SetMainCameraLocalPosition(Vector3::new(
            0.25,
            1.5466639995574951,
            -0.5473595261573792
        ),))
    );
    assert!(
        commands.contains(&SnappedCommand::SetMainCameraLocalEuler(Vector3::new(
            15.0, 0.0, 0.0
        ),))
    );
    assert!(commands.contains(&SnappedCommand::BecomeTargetRagdoll));
}

#[test]
fn attack_two_spawns_right_hand_blood_and_stops_audio() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Attacking = true;
    snapped.AttackID = 2;
    let mut unused_roll = || 1;

    let commands = snapped.update_attacking(
        SnappedAttackFrameContext {
            attack: SnappedAnimationSnapshot {
                time: 1.1,
                length: 2.0,
                speed: 1.0,
                ..SnappedAnimationSnapshot::default()
            },
            right_hand_position: Vector3::new(1.0, 2.0, 3.0),
            ..SnappedAttackFrameContext::default()
        },
        &mut unused_roll,
        SnappedAttackContext::default(),
    );

    assert_eq!(snapped.BloodSpawned, 2);
    assert!(
        commands.contains(&SnappedCommand::SpawnBloodEffect(Vector3::new(
            1.0, 2.0, 3.0
        ),))
    );
    assert!(commands.contains(&SnappedCommand::StopMyAudio));
}

#[test]
fn attack_one_second_blood_uses_left_hand_without_stopping_audio() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Attacking = true;
    snapped.AttackID = 1;
    snapped.BloodSpawned = 1;
    let mut unused_roll = || 1;

    let commands = snapped.update_attacking(
        SnappedAttackFrameContext {
            attack: SnappedAnimationSnapshot {
                time: 1.1,
                length: 2.0,
                speed: 1.0,
                ..SnappedAnimationSnapshot::default()
            },
            left_hand_position: Vector3::new(4.0, 5.0, 6.0),
            ..SnappedAttackFrameContext::default()
        },
        &mut unused_roll,
        SnappedAttackContext::default(),
    );

    assert_eq!(snapped.BloodSpawned, 2);
    assert!(
        commands.contains(&SnappedCommand::SpawnBloodEffect(Vector3::new(
            4.0, 5.0, 6.0
        ),))
    );
    assert!(!commands.contains(&SnappedCommand::StopMyAudio));
}

#[test]
fn armed_teleport_uses_two_metres_first_then_point_nine() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Armed = true;
    let context = SnappedTeleportContext {
        student_position: Vector3::new(1.0, 0.0, 0.0),
        student_forward: Vector3::new(0.0, 0.0, 1.0),
        random_pitch: 1.25,
        ..SnappedTeleportContext::default()
    };

    let first = snapped.teleport(context.clone());
    assert_eq!(snapped.Teleports, 1);
    assert!(
        first.contains(&SnappedCommand::SetSelfPosition(Vector3::new(
            1.0, 0.0, 2.0,
        )))
    );
    assert!(first.contains(&SnappedCommand::LookAtStudent(Vector3::new(1.0, 0.0, 0.0,))));
    assert_eq!(first.last(), Some(&SnappedCommand::SyncTransforms));

    let second = snapped.teleport(context);
    assert_eq!(snapped.Teleports, 2);
    assert!(
        second.contains(&SnappedCommand::SetSelfPosition(Vector3::new(
            1.0,
            0.0,
            0.8999999761581421,
        )))
    );
}

#[test]
fn unarmed_teleport_visits_every_non_null_weapon_without_breaking() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Weapons = vec![Some(1), None, Some(3)];

    let commands = snapped.teleport(SnappedTeleportContext {
        weapon_positions: vec![
            Some(Vector3::new(1.0, 2.0, 3.0)),
            None,
            Some(Vector3::new(4.0, 5.0, 6.0)),
        ],
        ..SnappedTeleportContext::default()
    });

    assert_eq!(snapped.Teleports, 0);
    assert!(!snapped.Armed);
    assert_eq!(snapped.GlitchTimeLimit, 1.0);
    let positions: Vec<_> = commands
        .iter()
        .filter_map(|command| match command {
            SnappedCommand::SetSelfPosition(position) => Some(*position),
            _ => None,
        })
        .collect();
    assert_eq!(
        positions,
        vec![Vector3::new(1.0, 2.0, 3.0), Vector3::new(4.0, 5.0, 6.0)]
    );
    assert_eq!(commands.last(), Some(&SnappedCommand::SyncTransforms));
}

#[test]
fn unarmed_teleport_with_no_weapons_only_equips_back_up_knife() {
    let mut snapped = SnappedYandereScript::new();
    snapped.Weapons = vec![None, None];
    snapped.BackUpKnife = Some(42);

    let commands = snapped.teleport(SnappedTeleportContext {
        female_senpai: true,
        ..SnappedTeleportContext::default()
    });

    assert!(snapped.Armed);
    assert_eq!(snapped.Knife, Some(42));
    assert_eq!(snapped.Teleports, 0);
    assert!(commands.contains(&SnappedCommand::SetSnapText("Kill her.".into())));
    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, SnappedCommand::SetSelfPosition(_)))
    );
    assert_eq!(commands.last(), Some(&SnappedCommand::SyncTransforms));
}

#[test]
fn equip_back_up_knife_resets_prompt_audio_hurry_and_armed_state() {
    let mut snapped = SnappedYandereScript::new();
    snapped.BackUpKnife = Some(42);
    snapped.HurryTimer = 12.0;

    let commands = snapped.equip_back_up_knife(false);

    assert_eq!(snapped.Knife, Some(42));
    assert!(snapped.Armed);
    assert_eq!(snapped.HurryTimer, 0.0);
    assert_eq!(
        commands,
        vec![
            SnappedCommand::ResetBackUpKnifePrompt,
            SnappedCommand::SetSnapText("Kill him.".into()),
            SnappedCommand::SetStaticNoiseVolume(0.0),
            SnappedCommand::SetStaticFade(0.0),
        ]
    );
}

#[test]
fn choose_attack_rejects_used_ids_and_places_target_with_matching_rotation() {
    let mut snapped = SnappedYandereScript::new();
    snapped.AttackAnims = (0..=5).map(|id| format!("attack_{id}")).collect();
    snapped.AttacksUsed = vec![false; 6];
    snapped.AttacksUsed[2] = true;
    snapped.Attacks = 1;
    snapped.BloodSpawned = 2;
    let mut rolls = vec![2, 2, 4].into_iter();
    let mut roll = || rolls.next().expect("missing deterministic attack roll");

    let commands = snapped.choose_attack(
        &mut roll,
        SnappedAttackContext {
            self_position: Vector3::new(1.0, 2.0, 3.0),
            self_forward: Vector3::new(0.0, 0.0, 1.0),
            self_rotation: Quaternion::IDENTITY,
            random_pitch: 1.25,
        },
    );

    assert!(rolls.next().is_none());
    assert_eq!(snapped.AttackID, 4);
    assert_eq!(snapped.Attacks, 2);
    assert!(snapped.AttacksUsed[4]);
    assert_eq!(snapped.BloodSpawned, 0);
    assert_eq!(snapped.GlitchTimer, 0.0);
    assert_eq!(snapped.GlitchTimeLimit, 0.5);
    assert!(commands.contains(&SnappedCommand::SetTargetTransform {
        position: Vector3::new(1.0, 2.0, 3.3),
        look_at: None,
        rotation: Some(Quaternion::IDENTITY),
    }));
    assert!(commands.contains(&SnappedCommand::SyncTransforms));
    assert!(commands.contains(&SnappedCommand::PlayAttackAnimation {
        attack_id: 4,
        target: false,
    }));
    assert_eq!(
        commands.last(),
        Some(&SnappedCommand::PlayAttackAnimation {
            attack_id: 4,
            target: true,
        })
    );
}

#[test]
fn set_glitches_toggles_the_exact_filter_subset_and_buzz() {
    let mut snapped = SnappedYandereScript::new();
    snapped.GlitchTimer = 4.0;

    let enabled = snapped.set_glitches(true, 1.25);
    assert_eq!(snapped.GlitchTimer, 0.0);
    for index in [1, 2, 4, 5, 6, 7, 10, 11] {
        assert!(enabled.contains(&SnappedCommand::SetGlitchEnabled {
            index,
            enabled: true,
        }));
    }
    assert!(!enabled.contains(&SnappedCommand::SetGlitchEnabled {
        index: 3,
        enabled: true,
    }));
    assert!(enabled.contains(&SnappedCommand::PlayBuzz {
        volume: 0.5,
        pitch: 1.25,
    }));

    let disabled = snapped.set_glitches(false, 1.75);
    assert!(!disabled.contains(&SnappedCommand::PlayBuzz {
        volume: 0.5,
        pitch: 1.75,
    }));
    assert!(disabled.contains(&SnappedCommand::SetGlitchEnabled {
        index: 11,
        enabled: false,
    }));
}
