//! Engine-independent port of `SnappedYandereScript`.
//!
//! Evidence: `decompiled/rea/snapped_yandere_script/` and
//! `decompiled/rea/snapped_yandere_script_evidence.json`.

use serde::{Deserialize, Serialize};

use crate::math::{Quaternion, Vector3, clamp01};

/// Commands executed by the engine adapter without coupling core logic to Unity.
#[derive(Clone, Debug, PartialEq)]
pub enum SnappedCommand {
    SetGlitchEnabled {
        index: usize,
        enabled: bool,
    },
    PlayBuzz {
        volume: f32,
        pitch: f32,
    },
    SetAttackAnimationSpeed {
        index: usize,
        speed: f32,
    },
    SetBackUpKnifeActive(bool),
    MoveController(Vector3),
    SetRotation(Quaternion),
    SetAnimationSpeed {
        animation: String,
        speed: f32,
    },
    CrossFadeAnimation(String),
    SetEulerAngles(Vector3),
    SetTargetTransform {
        position: Vector3,
        look_at: Option<Vector3>,
        rotation: Option<Quaternion>,
    },
    SyncTransforms,
    PlayAttackAnimation {
        attack_id: i32,
        target: bool,
    },
    ResetBackUpKnifePrompt,
    SetSnapText(String),
    SetStaticNoiseVolume(f32),
    SetStaticFade(f32),
    SetSelfPosition(Vector3),
    LookAtStudent(Vector3),
    SetSnapAlpha(f32),
    SetMainCameraParentToSelf,
    SetMainCameraLocalPosition(Vector3),
    SetMainCameraLocalEuler(Vector3),
    BecomeTargetRagdoll,
    SpawnBloodEffect(Vector3),
    StopMyAudio,
    PlayStareAtKnife,
    PlayRumble,
    BeginSuicideAnimation,
    SetKnifeLocalEuler(Vector3),
    SetStareWeight(f32),
    SetSuicidePromptAlpha(f32),
    SetSuicideWeight(f32),
    SetSuicideTime(f32),
    SetSuicideSpeed(f32),
    SetRumbleVolume(f32),
    DestroyNewDoIt,
    SpawnStabBloodEffect(Vector3),
    SetListenerEnabled(bool),
    DetachMainCamera,
    SetMainCameraWorldPosition(Vector3),
    SetMainCameraWorldEuler(Vector3),
    SetPlayerPref {
        key: String,
        value: i32,
    },
    LoadScene(String),
    SetCompressionParasite(f32),
    SetDistortedDistortion(f32),
    SetJukeboxVolume(f32),
    SetSnapStaticVolume(f32),
    SetSnapVoiceVolume(f32),
    SetMainCameraWorldRotation(Quaternion),
    PlayWhisperAtPoint {
        index: usize,
        position: Vector3,
    },
    SpawnDoIt {
        handle: usize,
        parent_position: Vector3,
        local_position: Vector3,
        local_euler: Vector3,
    },
    UpdateDOF(f32),
    SetCursorLocked(bool),
    SetCursorVisible(bool),
    SetTimeScale(f32),
    RestartAttackAfterGlitch {
        attack_id: i32,
        animation_speed: f32,
    },
    ResetWeaponPrompt {
        index: usize,
    },
    SetKnifeActive(bool),
    SetSuicidePromptText(String),
    SetSuicideSpriteEnabled(bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnappedStartContext {
    pub club_1_closed: bool,
    pub club_3_closed: bool,
    pub club_4_closed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnappedMovementContext {
    pub delta_time: f32,
    pub gravity: Vector3,
    pub vertical: f32,
    pub horizontal: f32,
    pub movement_forward: Vector3,
    pub current_euler: Vector3,
    pub input_device_type: i32,
    pub mouse_x: f32,
    pub xbox_joy_x: f32,
    pub sensitivity: i32,
    pub lb_pressed: bool,
    pub random_pitch: f32,
}

impl Default for SnappedMovementContext {
    fn default() -> Self {
        Self {
            delta_time: 0.0,
            gravity: Vector3::ZERO,
            vertical: 0.0,
            horizontal: 0.0,
            movement_forward: Vector3::new(0.0, 0.0, 1.0),
            current_euler: Vector3::ZERO,
            input_device_type: 0,
            mouse_x: 0.0,
            xbox_joy_x: 0.0,
            sensitivity: 1,
            lb_pressed: false,
            random_pitch: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnappedAttackContext {
    pub self_position: Vector3,
    pub self_forward: Vector3,
    pub self_rotation: Quaternion,
    pub random_pitch: f32,
}

impl Default for SnappedAttackContext {
    fn default() -> Self {
        Self {
            self_position: Vector3::ZERO,
            self_forward: Vector3::new(0.0, 0.0, 1.0),
            self_rotation: Quaternion::IDENTITY,
            random_pitch: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnappedTeleportContext {
    pub weapon_positions: Vec<Option<Vector3>>,
    pub student_position: Vector3,
    pub student_forward: Vector3,
    pub female_senpai: bool,
    pub random_pitch: f32,
}

impl Default for SnappedTeleportContext {
    fn default() -> Self {
        Self {
            weapon_positions: Vec::new(),
            student_position: Vector3::ZERO,
            student_forward: Vector3::new(0.0, 0.0, 1.0),
            female_senpai: false,
            random_pitch: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnappedAnimationSnapshot {
    pub time: f32,
    pub length: f32,
    pub speed: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnappedAttackFrameContext {
    pub attack: SnappedAnimationSnapshot,
    pub glitch_1_enabled: bool,
    pub right_hand_position: Vector3,
    pub left_hand_position: Vector3,
    pub right_foot_position: Vector3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnappedKillContext {
    pub delta_time: f32,
    pub snap_kill: SnappedAnimationSnapshot,
    pub stare: SnappedAnimationSnapshot,
    pub suicide: SnappedAnimationSnapshot,
    pub x_pressed: bool,
    pub suicide_prompt_alpha: f32,
    pub knife_position: Vector3,
    pub knife_local_euler: Vector3,
    pub debug: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnappedKillFrameContext {
    pub phase: SnappedKillContext,
    pub compression_parasite: f32,
    pub distorted_distortion: f32,
    pub static_noise_volume: f32,
    pub static_fade: f32,
    pub jukebox_volume: f32,
    pub snap_static_volume: f32,
    pub snap_alpha: f32,
    pub snap_voice_volume: f32,
    pub self_position: Vector3,
    pub self_rotation: Quaternion,
    pub target_position: Vector3,
    pub target_forward: Vector3,
    pub main_camera_position: Vector3,
    pub main_camera_rotation: Quaternion,
    pub final_snap_position: Vector3,
    pub final_snap_rotation: Quaternion,
    pub suicide_pov_position: Vector3,
    pub suicide_pov_rotation: Quaternion,
    pub rumble_volume: f32,
    pub voice_index: usize,
    pub do_it_handle: usize,
    pub snap_parent_position: Vector3,
    pub do_it_position: Vector3,
    pub do_it_euler: Vector3,
}

impl Default for SnappedKillFrameContext {
    fn default() -> Self {
        Self {
            phase: SnappedKillContext::default(),
            compression_parasite: 0.0,
            distorted_distortion: 0.0,
            static_noise_volume: 0.0,
            static_fade: 0.0,
            jukebox_volume: 0.0,
            snap_static_volume: 0.0,
            snap_alpha: 0.0,
            snap_voice_volume: 0.0,
            self_position: Vector3::ZERO,
            self_rotation: Quaternion::IDENTITY,
            target_position: Vector3::ZERO,
            target_forward: Vector3::ZERO,
            main_camera_position: Vector3::ZERO,
            main_camera_rotation: Quaternion::IDENTITY,
            final_snap_position: Vector3::ZERO,
            final_snap_rotation: Quaternion::IDENTITY,
            suicide_pov_position: Vector3::ZERO,
            suicide_pov_rotation: Quaternion::IDENTITY,
            rumble_volume: 0.0,
            voice_index: 0,
            do_it_handle: 0,
            snap_parent_position: Vector3::ZERO,
            do_it_position: Vector3::ZERO,
            do_it_euler: Vector3::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnappedWeaponPickup {
    pub handle: usize,
    pub active: bool,
    pub distance: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnappedCanMoveContext {
    pub delta_time: f32,
    pub snap_alpha: f32,
    pub self_position: Vector3,
    pub in_male_locker_room: bool,
    pub static_noise_volume: f32,
    pub static_fade: f32,
    pub teleport: SnappedTeleportContext,
    pub movement: SnappedMovementContext,
}

impl Default for SnappedCanMoveContext {
    fn default() -> Self {
        Self {
            delta_time: 0.0,
            snap_alpha: 0.0,
            self_position: Vector3::ZERO,
            in_male_locker_room: false,
            static_noise_volume: 0.0,
            static_fade: 0.0,
            teleport: SnappedTeleportContext::default(),
            movement: SnappedMovementContext::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnappedUpdateContext {
    pub delta_time: f32,
    pub time_scale: f32,
    pub plus_pressed: bool,
    pub minus_pressed: bool,
    pub glitch_1_enabled: bool,
    pub audio_is_end_snap: bool,
    pub random_pitch: f32,
    pub weapon_candidates: Vec<Option<SnappedWeaponPickup>>,
    pub female_senpai: bool,
    pub snap_alpha: f32,
    pub self_position: Vector3,
    pub in_male_locker_room: bool,
    pub static_noise_volume: f32,
    pub static_fade: f32,
    pub attack_frame: SnappedAttackFrameContext,
    pub attack_context: SnappedAttackContext,
    pub teleport: SnappedTeleportContext,
    pub movement: SnappedMovementContext,
    pub kill: SnappedKillFrameContext,
}

impl Default for SnappedUpdateContext {
    fn default() -> Self {
        Self {
            delta_time: 0.0,
            time_scale: 1.0,
            plus_pressed: false,
            minus_pressed: false,
            glitch_1_enabled: false,
            audio_is_end_snap: false,
            random_pitch: 1.0,
            weapon_candidates: Vec::new(),
            female_senpai: false,
            snap_alpha: 0.0,
            self_position: Vector3::ZERO,
            in_male_locker_room: false,
            static_noise_volume: 0.0,
            static_fade: 0.0,
            attack_frame: SnappedAttackFrameContext::default(),
            attack_context: SnappedAttackContext::default(),
            teleport: SnappedTeleportContext::default(),
            movement: SnappedMovementContext::default(),
            kill: SnappedKillFrameContext::default(),
        }
    }
}

fn quaternion_slerp(from: Quaternion, mut to: Quaternion, t: f32) -> Quaternion {
    let t = clamp01(t);
    let mut dot = from.x * to.x + from.y * to.y + from.z * to.z + from.w * to.w;
    if dot < 0.0 {
        to = Quaternion::new(-to.x, -to.y, -to.z, -to.w);
        dot = -dot;
    }
    dot = dot.clamp(-1.0, 1.0);

    if dot > 0.9995 {
        let result = Quaternion::new(
            from.x + (to.x - from.x) * t,
            from.y + (to.y - from.y) * t,
            from.z + (to.z - from.z) * t,
            from.w + (to.w - from.w) * t,
        );
        let magnitude =
            (result.x * result.x + result.y * result.y + result.z * result.z + result.w * result.w)
                .sqrt();
        return Quaternion::new(
            result.x / magnitude,
            result.y / magnitude,
            result.z / magnitude,
            result.w / magnitude,
        );
    }

    let theta = dot.acos();
    let sin_theta = theta.sin();
    let from_scale = ((1.0 - t) * theta).sin() / sin_theta;
    let to_scale = (t * theta).sin() / sin_theta;
    Quaternion::new(
        from.x * from_scale + to.x * to_scale,
        from.y * from_scale + to.y * to_scale,
        from.z * from_scale + to.z * to_scale,
        from.w * from_scale + to.w * to_scale,
    )
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * clamp01(t)
}

fn vector_lerp(from: Vector3, to: Vector3, t: f32) -> Vector3 {
    let t = clamp01(t);
    Vector3::new(
        from.x + (to.x - from.x) * t,
        from.y + (to.y - from.y) * t,
        from.z + (to.z - from.z) * t,
    )
}

fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + (target - current).signum() * max_delta
    }
}

fn vector_move_towards(from: Vector3, to: Vector3, max_delta: f32) -> Vector3 {
    let delta = Vector3::new(to.x - from.x, to.y - from.y, to.z - from.z);
    let distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    if distance <= max_delta || distance == 0.0 {
        return to;
    }
    let scale = max_delta / distance;
    Vector3::new(
        from.x + delta.x * scale,
        from.y + delta.y * scale,
        from.z + delta.z * scale,
    )
}

fn normalized_vector(value: Vector3) -> Vector3 {
    let magnitude = (value.x * value.x + value.y * value.y + value.z * value.z).sqrt();
    if magnitude > 0.00001 {
        Vector3::new(
            value.x / magnitude,
            value.y / magnitude,
            value.z / magnitude,
        )
    } else {
        Vector3::ZERO
    }
}

fn look_rotation(direction: Vector3) -> Quaternion {
    let forward = normalized_vector(direction);
    if forward == Vector3::ZERO {
        return Quaternion::IDENTITY;
    }
    let right = normalized_vector(Vector3::new(forward.z, 0.0, -forward.x));
    let up = Vector3::new(
        forward.y * right.z - forward.z * right.y,
        forward.z * right.x - forward.x * right.z,
        forward.x * right.y - forward.y * right.x,
    );

    let (m00, m01, m02) = (right.x, up.x, forward.x);
    let (m10, m11, m12) = (right.y, up.y, forward.y);
    let (m20, m21, m22) = (right.z, up.z, forward.z);
    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let scale = (trace + 1.0).sqrt() * 2.0;
        Quaternion::new(
            (m21 - m12) / scale,
            (m02 - m20) / scale,
            (m10 - m01) / scale,
            0.25 * scale,
        )
    } else if m00 > m11 && m00 > m22 {
        let scale = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        Quaternion::new(
            0.25 * scale,
            (m01 + m10) / scale,
            (m02 + m20) / scale,
            (m21 - m12) / scale,
        )
    } else if m11 > m22 {
        let scale = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        Quaternion::new(
            (m01 + m10) / scale,
            0.25 * scale,
            (m12 + m21) / scale,
            (m02 - m20) / scale,
        )
    } else {
        let scale = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        Quaternion::new(
            (m02 + m20) / scale,
            (m12 + m21) / scale,
            0.25 * scale,
            (m10 - m01) / scale,
        )
    }
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnappedYandereScript {
    pub MyController: Option<usize>,
    pub Glitch1: Option<usize>,
    pub Glitch2: Option<usize>,
    pub Glitch3: Option<usize>,
    pub Glitch4: Option<usize>,
    pub Glitch5: Option<usize>,
    pub Glitch6: Option<usize>,
    pub Glitch7: Option<usize>,
    pub Glitch8: Option<usize>,
    pub Glitch9: Option<usize>,
    pub Glitch10: Option<usize>,
    pub Glitch11: Option<usize>,
    pub CompressionFX: Option<usize>,
    pub Distorted: Option<usize>,
    pub TiltShift: Option<usize>,
    pub TiltShiftV: Option<usize>,
    pub Static: Option<usize>,
    pub StudentManager: Option<usize>,
    pub TargetStudent: Option<usize>,
    pub InputDevice: Option<usize>,
    pub StabBloodEffect: Option<usize>,
    pub BloodEffect: Option<usize>,
    pub NewDoIt: Option<usize>,
    pub BackUpKnife: Option<usize>,
    pub Knife: Option<usize>,
    pub MyListener: Option<usize>,
    pub SnapAttackPivot: Option<usize>,
    pub FinalSnapPOV: Option<usize>,
    pub SuicidePOV: Option<usize>,
    pub RightFoot: Option<usize>,
    pub RightHand: Option<usize>,
    pub LeftHand: Option<usize>,
    pub Spine: Option<usize>,
    pub StaticNoise: Option<usize>,
    pub AttackAudio: Option<usize>,
    pub SnapStatic: Option<usize>,
    pub SnapVoice: Option<usize>,
    pub Jukebox: Option<usize>,
    pub MyAudio: Option<usize>,
    pub Rumble: Option<usize>,
    pub EndSNAP: Option<usize>,
    pub SNAPLabel: Option<usize>,
    pub MainCamera: Option<usize>,
    pub MyAnim: Option<usize>,
    pub Buzz: Option<usize>,
    pub Whispers: Vec<usize>,
    pub FemaleDeathScreams: Vec<usize>,
    pub MaleDeathScreams: Vec<usize>,
    pub AttackSFX: Vec<usize>,
    pub DoIt: Option<usize>,
    pub SuicideSprite: Option<usize>,
    pub SuicidePrompt: Option<usize>,
    pub KillingSenpai: bool,
    pub Attacking: bool,
    pub CanMove: bool,
    pub SpeedUp: bool,
    pub Whisper: bool,
    pub Armed: bool,
    pub IdleAnim: String,
    pub WalkAnim: String,
    pub ImpatienceLimit: f32,
    pub GlitchTimeLimit: f32,
    pub WhisperTimer: f32,
    pub AttackTimer: f32,
    pub GlitchTimer: f32,
    pub ImpatienceTimer: f32,
    pub ListenTimer: f32,
    pub HurryTimer: f32,
    pub AnimSpeed: f32,
    pub Target: f32,
    pub Speed: f32,
    pub DOF: f32,
    pub BloodSpawned: i32,
    pub AttackPhase: i32,
    pub Teleports: i32,
    pub AttackID: i32,
    pub VoiceID: i32,
    pub Attacks: i32,
    pub Taps: i32,
    pub AttackAnims: Vec<String>,
    pub Weapons: Vec<Option<usize>>,
    pub AttacksUsed: Vec<bool>,
}

impl Default for SnappedYandereScript {
    fn default() -> Self {
        Self {
            MyController: None,
            Glitch1: None,
            Glitch2: None,
            Glitch3: None,
            Glitch4: None,
            Glitch5: None,
            Glitch6: None,
            Glitch7: None,
            Glitch8: None,
            Glitch9: None,
            Glitch10: None,
            Glitch11: None,
            CompressionFX: None,
            Distorted: None,
            TiltShift: None,
            TiltShiftV: None,
            Static: None,
            StudentManager: None,
            TargetStudent: None,
            InputDevice: None,
            StabBloodEffect: None,
            BloodEffect: None,
            NewDoIt: None,
            BackUpKnife: None,
            Knife: None,
            MyListener: None,
            SnapAttackPivot: None,
            FinalSnapPOV: None,
            SuicidePOV: None,
            RightFoot: None,
            RightHand: None,
            LeftHand: None,
            Spine: None,
            StaticNoise: None,
            AttackAudio: None,
            SnapStatic: None,
            SnapVoice: None,
            Jukebox: None,
            MyAudio: None,
            Rumble: None,
            EndSNAP: None,
            SNAPLabel: None,
            MainCamera: None,
            MyAnim: None,
            Buzz: None,
            Whispers: Vec::new(),
            FemaleDeathScreams: Vec::new(),
            MaleDeathScreams: Vec::new(),
            AttackSFX: Vec::new(),
            DoIt: None,
            SuicideSprite: None,
            SuicidePrompt: None,
            KillingSenpai: false,
            Attacking: false,
            CanMove: false,
            SpeedUp: false,
            Whisper: false,
            Armed: false,
            IdleAnim: String::new(),
            WalkAnim: String::new(),
            ImpatienceLimit: 0.0,
            GlitchTimeLimit: 0.0,
            WhisperTimer: 0.0,
            AttackTimer: 0.0,
            GlitchTimer: 0.0,
            ImpatienceTimer: 0.0,
            ListenTimer: 0.0,
            HurryTimer: 0.0,
            AnimSpeed: 0.0,
            Target: 0.0,
            Speed: 0.0,
            DOF: 0.0,
            BloodSpawned: 0,
            AttackPhase: 0,
            Teleports: 0,
            AttackID: 0,
            VoiceID: 0,
            Attacks: 0,
            Taps: 0,
            AttackAnims: Vec::new(),
            Weapons: Vec::new(),
            AttacksUsed: Vec::new(),
        }
    }
}

impl SnappedYandereScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `Update` (0x060021d0), with engine effects emitted as commands.
    pub fn update<F>(
        &mut self,
        mut context: SnappedUpdateContext,
        random_attack_id: &mut F,
    ) -> Vec<SnappedCommand>
    where
        F: FnMut() -> i32,
    {
        let dt = context.delta_time;
        let mut time_scale = context.time_scale;
        let mut commands = vec![
            SnappedCommand::SetCursorLocked(true),
            SnappedCommand::SetCursorVisible(false),
        ];
        if context.plus_pressed && time_scale < 10.0 {
            time_scale += 1.0;
            commands.push(SnappedCommand::SetTimeScale(time_scale));
        }
        if context.minus_pressed && time_scale > 1.0 {
            time_scale -= 1.0;
            commands.push(SnappedCommand::SetTimeScale(time_scale));
        }

        let (glitch_commands, glitch_expired) = self.update_glitch(
            dt,
            context.glitch_1_enabled,
            context.audio_is_end_snap,
            context.random_pitch,
            context.attack_frame.attack.speed,
        );
        commands.extend(glitch_commands);
        context.attack_frame.glitch_1_enabled = context.glitch_1_enabled && !glitch_expired;
        commands
            .extend(self.update_weapon_pickup(&context.weapon_candidates, context.female_senpai));

        let input_device_type = context.movement.input_device_type;
        if self.CanMove {
            context.movement.delta_time = dt;
            context.teleport.random_pitch = context.random_pitch;
            context.teleport.female_senpai = context.female_senpai;
            commands.extend(self.update_can_move(SnappedCanMoveContext {
                delta_time: dt,
                snap_alpha: context.snap_alpha,
                self_position: context.self_position,
                in_male_locker_room: context.in_male_locker_room,
                static_noise_volume: context.static_noise_volume,
                static_fade: context.static_fade,
                teleport: context.teleport,
                movement: context.movement,
            }));
        } else if self.Attacking {
            context.attack_context.random_pitch = context.random_pitch;
            commands.extend(self.update_attacking(
                context.attack_frame,
                random_attack_id,
                context.attack_context,
            ));
        } else if self.KillingSenpai {
            context.kill.phase.delta_time = dt;
            commands.extend(self.update_killing_senpai(context.kill));
        }

        commands.extend(self.update_prompt(input_device_type, dt));
        commands
    }

    fn update_glitch(
        &mut self,
        delta_time: f32,
        enabled: bool,
        audio_is_end_snap: bool,
        random_pitch: f32,
        attack_speed: f32,
    ) -> (Vec<SnappedCommand>, bool) {
        let mut commands = Vec::new();
        let mut expired = false;
        if enabled {
            self.GlitchTimer += if self.Attacking {
                delta_time * attack_speed
            } else {
                delta_time
            };
            if self.GlitchTimer > self.GlitchTimeLimit {
                expired = true;
                commands.extend(self.set_glitches(false, random_pitch));
                if !audio_is_end_snap {
                    commands.push(SnappedCommand::StopMyAudio);
                }
                if self.Attacking {
                    commands.push(SnappedCommand::RestartAttackAfterGlitch {
                        attack_id: self.AttackID,
                        animation_speed: attack_speed + 0.10000000149011612,
                    });
                }
            }
        }
        (commands, expired)
    }

    fn update_prompt(&mut self, input_device_type: i32, delta_time: f32) -> Vec<SnappedCommand> {
        let commands = if input_device_type == 2 {
            vec![
                SnappedCommand::SetSuicidePromptText("F".into()),
                SnappedCommand::SetSuicideSpriteEnabled(false),
            ]
        } else {
            vec![
                SnappedCommand::SetSuicidePromptText(String::new()),
                SnappedCommand::SetSuicideSpriteEnabled(true),
            ]
        };
        if self.ListenTimer > 0.0 {
            self.ListenTimer = move_towards(self.ListenTimer, 0.0, delta_time);
        }
        commands
    }

    /// Port of `RotateTowardsTarget` (0x060021d3).
    pub fn rotate_towards_target(
        &self,
        current_rotation: Quaternion,
        target_rotation: Quaternion,
        delta_time: f32,
    ) -> SnappedCommand {
        SnappedCommand::SetRotation(quaternion_slerp(
            current_rotation,
            target_rotation,
            delta_time * 10.0,
        ))
    }

    /// Port of `MoveTowardsTarget` (0x060021d2).
    pub fn move_towards_target(
        &self,
        current_position: Vector3,
        target_position: Vector3,
        delta_time: f32,
    ) -> SnappedCommand {
        let scale = delta_time * 10.0;
        SnappedCommand::MoveController(Vector3::new(
            (target_position.x - current_position.x) * scale,
            (target_position.y - current_position.y) * scale,
            (target_position.z - current_position.z) * scale,
        ))
    }

    /// Port of `Start` (0x060021cf).
    pub fn start(&mut self, context: SnappedStartContext) -> Vec<SnappedCommand> {
        let mut commands = Vec::new();
        for index in 1..=5 {
            commands.push(SnappedCommand::SetAttackAnimationSpeed { index, speed: 1.5 });
        }
        if context.club_1_closed {
            self.Weapons[0] = None;
            self.Weapons[5] = None;
        }
        if context.club_4_closed {
            self.Weapons[3] = None;
        }
        if context.club_3_closed {
            self.Weapons[6] = None;
        }
        commands.push(SnappedCommand::SetBackUpKnifeActive(true));
        commands
    }

    /// Port of `UpdateMovement` (0x060021d1).
    pub fn update_movement(&mut self, context: SnappedMovementContext) -> Vec<SnappedCommand> {
        let dt = context.delta_time;
        let mut commands = vec![SnappedCommand::MoveController(Vector3::new(
            context.gravity.x * dt,
            context.gravity.y * dt,
            context.gravity.z * dt,
        ))];

        let mut forward = context.movement_forward;
        forward.y = 0.0;
        let magnitude = (forward.x * forward.x + forward.z * forward.z).sqrt();
        if magnitude > 0.00001 {
            forward.x /= magnitude;
            forward.z /= magnitude;
        } else {
            forward = Vector3::ZERO;
        }
        let right = Vector3::new(forward.z, 0.0, -forward.x);
        let movement = Vector3::new(
            right.x * context.horizontal + forward.x * context.vertical,
            0.0,
            right.z * context.horizontal + forward.z * context.vertical,
        );

        if context.vertical.abs() > 0.5 || context.horizontal.abs() > 0.5 {
            let speed = context.vertical.abs() + context.horizontal.abs();
            commands.push(SnappedCommand::SetAnimationSpeed {
                animation: self.WalkAnim.clone(),
                speed,
            });
            if speed > 1.0 {
                commands.push(SnappedCommand::SetAnimationSpeed {
                    animation: self.WalkAnim.clone(),
                    speed: 1.0,
                });
            }
            commands.push(SnappedCommand::CrossFadeAnimation(self.WalkAnim.clone()));
            commands.push(SnappedCommand::MoveController(Vector3::new(
                movement.x * dt,
                movement.y * dt,
                movement.z * dt,
            )));
        } else {
            commands.push(SnappedCommand::CrossFadeAnimation(self.IdleAnim.clone()));
        }

        let look_axis = if context.input_device_type == 1 {
            context.xbox_joy_x
        } else {
            context.mouse_x
        } * context.sensitivity as f32;
        if look_axis != 0.0 {
            commands.push(SnappedCommand::SetEulerAngles(Vector3::new(
                context.current_euler.x,
                context.current_euler.y + look_axis * 36.0 * dt,
                context.current_euler.z,
            )));
        }

        if context.lb_pressed {
            commands.push(SnappedCommand::MoveController(Vector3::new(
                movement.x * 4.0,
                movement.y * 4.0,
                movement.z * 4.0,
            )));
            commands.extend(self.set_glitches(true, context.random_pitch));
            self.GlitchTimeLimit = 0.10000000149011612;
        }
        commands
    }

    /// Port of `SetGlitches` (0x060021d4).
    pub fn set_glitches(&mut self, enabled: bool, random_pitch: f32) -> Vec<SnappedCommand> {
        self.GlitchTimer = 0.0;
        let mut commands = Vec::new();
        for index in [1, 2, 4, 5, 6, 7, 10, 11] {
            commands.push(SnappedCommand::SetGlitchEnabled { index, enabled });
        }
        if enabled {
            commands.push(SnappedCommand::PlayBuzz {
                volume: 0.5,
                pitch: random_pitch,
            });
        }
        commands
    }

    /// Port of weapon pickup/current-knife activation in `Update`.
    pub fn update_weapon_pickup(
        &mut self,
        candidates: &[Option<SnappedWeaponPickup>],
        female_senpai: bool,
    ) -> Vec<SnappedCommand> {
        let mut commands = Vec::new();
        if self.Armed {
            commands.push(SnappedCommand::SetKnifeActive(true));
            return commands;
        }

        for index in 0..self.Weapons.len() {
            if self.Weapons[index].is_none() {
                continue;
            }
            let Some(candidate) = candidates.get(index).copied().flatten() else {
                continue;
            };
            if candidate.active && candidate.distance < 1.5 {
                commands.push(SnappedCommand::ResetWeaponPrompt { index });
                commands.push(SnappedCommand::SetSnapText(if female_senpai {
                    "Kill her.".into()
                } else {
                    "Kill him.".into()
                }));
                commands.push(SnappedCommand::SetStaticNoiseVolume(0.0));
                commands.push(SnappedCommand::SetStaticFade(0.0));
                self.HurryTimer = 0.0;
                self.Knife = Some(candidate.handle);
                self.Armed = true;
            }
        }
        commands
    }

    /// Port of the CanMove branch in `Update`.
    pub fn update_can_move(&mut self, context: SnappedCanMoveContext) -> Vec<SnappedCommand> {
        let dt = context.delta_time;
        let mut commands = vec![SnappedCommand::SetSnapAlpha(move_towards(
            context.snap_alpha,
            1.0,
            dt * 0.20000000298023224,
        ))];
        self.HurryTimer += dt;

        if self.HurryTimer > 40.0
            || context.self_position.y < -0.10000000149011612
            || context.in_male_locker_room
        {
            commands.extend(self.teleport(context.teleport));
            self.HurryTimer = 0.0;
            commands.push(SnappedCommand::SetStaticFade(0.0));
            commands.push(SnappedCommand::SetStaticNoiseVolume(0.0));
        } else if self.HurryTimer > 30.0 {
            commands.push(SnappedCommand::SetStaticNoiseVolume(
                context.static_noise_volume + dt * 0.10000000149011612,
            ));
            commands.push(SnappedCommand::SetStaticFade(
                context.static_fade + dt * 0.10000000149011612,
            ));
        }
        commands.extend(self.update_movement(context.movement));
        commands
    }

    /// Port of the common KillingSenpai branch plus AttackPhase dispatch.
    pub fn update_killing_senpai(
        &mut self,
        context: SnappedKillFrameContext,
    ) -> Vec<SnappedCommand> {
        let dt = context.phase.delta_time;
        let mut commands = vec![
            SnappedCommand::SetCompressionParasite(move_towards(
                context.compression_parasite,
                0.0,
                dt,
            )),
            SnappedCommand::SetDistortedDistortion(move_towards(
                context.distorted_distortion,
                0.0,
                dt,
            )),
            SnappedCommand::SetStaticNoiseVolume(context.static_noise_volume - dt * 0.5),
            SnappedCommand::SetStaticFade(move_towards(context.static_fade, 0.0, dt * 0.5)),
            SnappedCommand::SetJukeboxVolume(context.jukebox_volume - dt * 0.5),
            SnappedCommand::SetSnapStaticVolume(
                context.snap_static_volume - dt * 0.5 * 0.20000000298023224,
            ),
            SnappedCommand::SetSnapAlpha(move_towards(context.snap_alpha, 0.0, dt * 0.5)),
            SnappedCommand::SetSnapVoiceVolume(context.snap_voice_volume - dt),
        ];

        let look_direction = Vector3::new(
            context.target_position.x - context.self_position.x,
            context.target_position.y - context.self_position.y,
            context.target_position.z - context.self_position.z,
        );
        commands.push(SnappedCommand::SetRotation(quaternion_slerp(
            context.self_rotation,
            look_rotation(look_direction),
            dt,
        )));
        let destination = Vector3::new(
            context.target_position.x + context.target_forward.x,
            context.target_position.y + context.target_forward.y,
            context.target_position.z + context.target_forward.z,
        );
        commands.push(SnappedCommand::SetSelfPosition(vector_move_towards(
            context.self_position,
            destination,
            dt,
        )));
        self.Speed += dt;

        let (camera_target_position, camera_target_rotation, camera_factor) =
            if self.AttackPhase < 3 {
                (
                    context.final_snap_position,
                    context.final_snap_rotation,
                    dt * self.Speed * 0.3333300054073334,
                )
            } else {
                (
                    context.suicide_pov_position,
                    context.suicide_pov_rotation,
                    dt * self.Speed * 0.10000000149011612,
                )
            };
        let camera_position = vector_lerp(
            context.main_camera_position,
            camera_target_position,
            camera_factor,
        );
        let camera_rotation = quaternion_slerp(
            context.main_camera_rotation,
            camera_target_rotation,
            camera_factor,
        );
        commands.push(SnappedCommand::SetMainCameraWorldPosition(camera_position));
        commands.push(SnappedCommand::SetMainCameraWorldRotation(camera_rotation));

        if self.AttackPhase >= 3 && self.Whisper {
            let rumble_volume = move_towards(context.rumble_volume, 0.5, dt * 0.05);
            commands.push(SnappedCommand::SetRumbleVolume(rumble_volume));
            self.WhisperTimer += dt;
            if self.WhisperTimer > 0.5 {
                self.WhisperTimer = 0.0;
                let offset = 11.0 - 10.0 * rumble_volume * 2.0;
                commands.push(SnappedCommand::PlayWhisperAtPoint {
                    index: context.voice_index,
                    position: Vector3::new(
                        camera_position.x + offset,
                        camera_position.y + offset,
                        camera_position.z + offset,
                    ),
                });
                self.NewDoIt = Some(context.do_it_handle);
                commands.push(SnappedCommand::SpawnDoIt {
                    handle: context.do_it_handle,
                    parent_position: context.snap_parent_position,
                    local_position: context.do_it_position,
                    local_euler: context.do_it_euler,
                });
            }
            self.DOF = lerp(self.DOF, 0.6666600108146667, dt);
            commands.push(SnappedCommand::UpdateDOF(self.DOF));
        }

        commands.extend(self.update_attack_phase(context.phase));
        commands
    }

    /// Port of the AttackPhase dispatch in `Update` (0x060021d0).
    pub fn update_attack_phase(&mut self, context: SnappedKillContext) -> Vec<SnappedCommand> {
        let dt = context.delta_time;
        let mut commands = Vec::new();
        match self.AttackPhase {
            0 | 1 => {
                let threshold = if self.AttackPhase == 0 {
                    0.20000000298023224
                } else {
                    0.36000001430511475
                };
                if context.snap_kill.time > context.snap_kill.length * threshold {
                    commands.push(SnappedCommand::SpawnBloodEffect(context.knife_position));
                    self.AttackPhase += 1;
                }
            }
            2 => {
                if context.snap_kill.time > 13.0 {
                    commands.push(SnappedCommand::PlayStareAtKnife);
                    self.Whisper = true;
                    commands.push(SnappedCommand::PlayRumble);
                    self.Speed = 0.0;
                    self.AttackPhase += 1;
                }
            }
            3 => {
                commands.push(SnappedCommand::SetKnifeLocalEuler(vector_lerp(
                    context.knife_local_euler,
                    Vector3::ZERO,
                    dt * self.Speed,
                )));
                let stare_weight = lerp(context.stare.weight, 1.0, dt * self.Speed);
                commands.push(SnappedCommand::SetStareWeight(stare_weight));
                if stare_weight > 0.9990000128746033 {
                    commands.push(SnappedCommand::SetSuicidePromptAlpha(
                        context.suicide_prompt_alpha + dt,
                    ));
                    self.ImpatienceTimer += dt;
                    if context.x_pressed || self.ImpatienceTimer > self.ImpatienceLimit {
                        commands.push(SnappedCommand::BeginSuicideAnimation);
                        self.AttackPhase += 1;
                        if self.ImpatienceTimer > self.ImpatienceLimit {
                            self.ImpatienceLimit = 2.0;
                            self.ImpatienceTimer = 0.0;
                        }
                        self.Taps += 1;
                    }
                }
            }
            4 | 5 => {
                if self.AttackPhase == 4 {
                    commands.push(SnappedCommand::SetSuicidePromptAlpha(
                        context.suicide_prompt_alpha + dt,
                    ));
                }
                self.ImpatienceTimer += dt;
                if context.x_pressed || self.ImpatienceTimer > self.ImpatienceLimit {
                    self.Target += 0.10000000149011612;
                    self.SpeedUp = true;
                    if self.ImpatienceTimer > self.ImpatienceLimit {
                        self.ImpatienceLimit = 2.0;
                        self.ImpatienceTimer = 0.0;
                    }
                    self.Taps += 1;
                }

                if self.SpeedUp {
                    self.AnimSpeed += dt;
                    if self.AnimSpeed > 1.0 {
                        self.SpeedUp = false;
                    }
                } else {
                    self.AnimSpeed = move_towards(self.AnimSpeed, 0.0, dt);
                }

                if self.AttackPhase == 4 {
                    let weight = lerp(context.suicide.weight, self.Target, self.AnimSpeed * dt);
                    commands.push(SnappedCommand::SetSuicideWeight(weight));
                    if weight >= 1.0 {
                        self.SpeedUp = false;
                        self.AnimSpeed = 0.0;
                        self.Target = 2.0;
                        self.AttackPhase += 1;
                    }
                } else {
                    let time = lerp(context.suicide.time, self.Target, self.AnimSpeed * dt);
                    commands.push(SnappedCommand::SetSuicideTime(time));
                    if time >= 3.6666600704193115 {
                        commands.push(SnappedCommand::SetSuicideSpeed(1.0));
                        commands.push(SnappedCommand::SetSuicidePromptAlpha(0.0));
                        commands.push(SnappedCommand::SetRumbleVolume(0.0));
                        commands.push(SnappedCommand::DestroyNewDoIt);
                        self.Whisper = false;
                        self.AttackPhase += 1;
                    }
                }
            }
            6 => {
                if context.suicide.time >= context.suicide.length * 0.35499998927116394 {
                    commands.push(SnappedCommand::SpawnStabBloodEffect(context.knife_position));
                    self.AttackPhase += 1;
                }
            }
            _ => {
                if context.suicide.time >= context.suicide.length * 0.4749999940395355 {
                    commands.push(SnappedCommand::SetListenerEnabled(false));
                    commands.push(SnappedCommand::DetachMainCamera);
                    commands.push(SnappedCommand::SetMainCameraWorldPosition(Vector3::new(
                        0.0, 2025.0, -11.0,
                    )));
                    commands.push(SnappedCommand::SetMainCameraWorldEuler(Vector3::ZERO));
                    if context.suicide.time >= context.suicide.length {
                        if !context.debug {
                            commands.push(SnappedCommand::SetPlayerPref {
                                key: "SNAP".into(),
                                value: 1,
                            });
                            commands.push(SnappedCommand::SetPlayerPref {
                                key: "a".into(),
                                value: 1,
                            });
                        }
                        commands.push(SnappedCommand::LoadScene("LoadingScene".into()));
                    }
                }
            }
        }
        commands
    }

    /// Port of the `Attacking` branch of `Update` (0x060021d0).
    pub fn update_attacking<F>(
        &mut self,
        context: SnappedAttackFrameContext,
        random_attack_id: &mut F,
        attack_context: SnappedAttackContext,
    ) -> Vec<SnappedCommand>
    where
        F: FnMut() -> i32,
    {
        let mut commands = vec![SnappedCommand::SetSnapAlpha(0.0)];
        if context.attack.speed == 0.0 {
            commands.push(SnappedCommand::SetAttackAnimationSpeed {
                index: self.AttackID as usize,
                speed: 1.0,
            });
        }

        if context.attack.time >= context.attack.length {
            if self.Attacks < 5 {
                commands.extend(self.choose_attack(random_attack_id, attack_context));
                return commands;
            }
            commands.push(SnappedCommand::SetMainCameraParentToSelf);
            commands.push(SnappedCommand::SetMainCameraLocalPosition(Vector3::new(
                0.25,
                1.5466639995574951,
                -0.5473595261573792,
            )));
            commands.push(SnappedCommand::SetMainCameraLocalEuler(Vector3::new(
                15.0, 0.0, 0.0,
            )));
            commands.extend(self.set_glitches(true, attack_context.random_pitch));
            self.GlitchTimeLimit = 0.5;
            commands.push(SnappedCommand::BecomeTargetRagdoll);
            for index in 1..=5 {
                self.AttacksUsed[index] = false;
            }
            self.Attacking = false;
            self.CanMove = true;
            self.Attacks = 0;
            return commands;
        }

        if context.glitch_1_enabled || self.BloodSpawned >= 2 {
            return commands;
        }

        match self.AttackID {
            1 => {
                if self.BloodSpawned == 0 {
                    if context.attack.time > 0.25 {
                        commands.push(SnappedCommand::SpawnBloodEffect(
                            context.right_hand_position,
                        ));
                        commands.push(SnappedCommand::StopMyAudio);
                        self.BloodSpawned += 1;
                    }
                } else if context.attack.time > 1.0 {
                    commands.push(SnappedCommand::SpawnBloodEffect(context.left_hand_position));
                    self.BloodSpawned += 1;
                }
            }
            2 if context.attack.time > 1.0 => {
                commands.push(SnappedCommand::SpawnBloodEffect(
                    context.right_hand_position,
                ));
                self.BloodSpawned += 2;
                commands.push(SnappedCommand::StopMyAudio);
            }
            3 if context.attack.time > 0.5 => {
                commands.push(SnappedCommand::SpawnBloodEffect(
                    context.right_hand_position,
                ));
                self.BloodSpawned += 2;
                commands.push(SnappedCommand::StopMyAudio);
            }
            4 if context.attack.time > 0.5 => {
                commands.push(SnappedCommand::StopMyAudio);
            }
            5 => {
                if self.BloodSpawned == 0 {
                    if context.attack.time > 0.25 {
                        commands.push(SnappedCommand::SpawnBloodEffect(
                            context.right_foot_position,
                        ));
                        commands.push(SnappedCommand::StopMyAudio);
                        self.BloodSpawned += 1;
                    }
                } else if context.attack.time > 0.8999999761581421 {
                    commands.push(SnappedCommand::SpawnBloodEffect(
                        context.right_foot_position,
                    ));
                    self.BloodSpawned += 1;
                }
            }
            _ => {}
        }
        commands
    }

    /// Port of `EquipBackUpKnife` (0x060021d7).
    pub fn equip_back_up_knife(&mut self, female_senpai: bool) -> Vec<SnappedCommand> {
        let commands = vec![
            SnappedCommand::ResetBackUpKnifePrompt,
            SnappedCommand::SetSnapText(if female_senpai {
                "Kill her.".into()
            } else {
                "Kill him.".into()
            }),
            SnappedCommand::SetStaticNoiseVolume(0.0),
            SnappedCommand::SetStaticFade(0.0),
        ];
        self.HurryTimer = 0.0;
        self.Knife = self.BackUpKnife;
        self.Armed = true;
        commands
    }

    /// Port of `Teleport` (0x060021d6).
    pub fn teleport(&mut self, context: SnappedTeleportContext) -> Vec<SnappedCommand> {
        let mut commands = Vec::new();
        if !self.Armed {
            if self.Weapons.iter().all(Option::is_none) {
                commands.extend(self.equip_back_up_knife(context.female_senpai));
            } else {
                for index in 0..self.Weapons.len() {
                    if self.Weapons[index].is_some() {
                        commands.extend(self.set_glitches(true, context.random_pitch));
                        self.GlitchTimeLimit = 1.0;
                        let position = context.weapon_positions[index]
                            .expect("non-null weapon must have a transform position");
                        commands.push(SnappedCommand::SetSelfPosition(position));
                    }
                }
            }
        } else {
            self.Teleports += 1;
            commands.extend(self.set_glitches(true, context.random_pitch));
            self.GlitchTimeLimit = 1.0;
            let distance = if self.Teleports == 1 {
                2.0
            } else {
                0.8999999761581421
            };
            commands.push(SnappedCommand::SetSelfPosition(Vector3::new(
                context.student_position.x + context.student_forward.x * distance,
                context.student_position.y + context.student_forward.y * distance,
                context.student_position.z + context.student_forward.z * distance,
            )));
            commands.push(SnappedCommand::LookAtStudent(context.student_position));
        }
        commands.push(SnappedCommand::SyncTransforms);
        commands
    }

    /// Port of `ChooseAttack` (0x060021d5). The callback is Random.Range(1, 6).
    pub fn choose_attack<F>(
        &mut self,
        random_attack_id: &mut F,
        context: SnappedAttackContext,
    ) -> Vec<SnappedCommand>
    where
        F: FnMut() -> i32,
    {
        self.BloodSpawned = 0;
        let mut commands = self.set_glitches(true, context.random_pitch);
        self.GlitchTimeLimit = 0.5;

        self.AttackID = random_attack_id();
        while self.AttacksUsed[self.AttackID as usize] {
            self.AttackID = random_attack_id();
        }
        self.AttacksUsed[self.AttackID as usize] = true;
        self.Attacks += 1;

        let distance = match self.AttackID {
            1 => 0.00009999999747378752,
            2 => 0.5,
            3 | 4 => 0.30000001192092896,
            5 => 0.6666600108146667,
            _ => 0.0,
        };
        let target_position = Vector3::new(
            context.self_position.x + context.self_forward.x * distance,
            context.self_position.y + context.self_forward.y * distance,
            context.self_position.z + context.self_forward.z * distance,
        );
        commands.push(SnappedCommand::SetTargetTransform {
            position: target_position,
            look_at: if (1..=3).contains(&self.AttackID) {
                Some(context.self_position)
            } else {
                None
            },
            rotation: if (4..=5).contains(&self.AttackID) {
                Some(context.self_rotation)
            } else {
                None
            },
        });
        commands.push(SnappedCommand::SyncTransforms);
        commands.push(SnappedCommand::PlayAttackAnimation {
            attack_id: self.AttackID,
            target: false,
        });
        commands.push(SnappedCommand::PlayAttackAnimation {
            attack_id: self.AttackID,
            target: true,
        });
        commands
    }
}
