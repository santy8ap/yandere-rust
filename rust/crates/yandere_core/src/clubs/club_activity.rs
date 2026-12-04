//! Scene setup from `ClubManagerScript.ClubActivity` (method 0x060013ae).
//!
//! Reconstructed from CIL inspected with REA in Assembly-CSharp.dll SHA-256
//! ba1cad558f9a7661e7e8da093cf071d9ecca313beab3d2ab96134a2a7c3708a4,
//! MVID 21726296-7719-4c5f-b084-bbb044d2415a. ILSpy supplies the C# reconstruction.
//! Local evidence is retained in decompiled/rea/club_activity_2026-12-03.json.
//! Effects are ordered scene commands. Apply `prepare_club_activity`, capture
//! the resulting student state, then apply `club_activity`. StopMoving can
//! change Alive and UpdateDrama changes destination transforms. The engine
//! resolves scene destinations and animation slots and applies SyncTransforms last.

use std::collections::BTreeSet;

use crate::club_manager::{ClubManager, ClubWorld};
use crate::enums::ClubType;
use crate::math::Vector3;

/// Scene snapshot captured after applying `ClubManager::prepare_club_activity`.
#[derive(Clone, Debug, Default)]
pub struct ClubActivityInput {
    pub world: ClubWorld,
    /// The selected `ClubNStudents` array, including its original slot order.
    /// IDs absent from `world.students` represent null student references.
    pub participants: Vec<usize>,
    pub tranquil_students: BTreeSet<usize>,
    pub students_in_clubwear: BTreeSet<usize>,
    pub player_in_clubwear: bool,
    pub memorial_active: bool,
    /// `GameGlobals.Eighties`, independent of the manager's `Eighties` field.
    pub global_eighties: bool,
    /// `DateGlobals.Week`, independent of `StudentManager.Week`.
    pub global_week: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityActor {
    Player,
    Student(usize),
}

/// References to transforms that must come from the scene configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActivityDestination {
    ActivitySpot { club: ClubType, slot: usize },
    CurrentDestination,
    StudentClubSpot(usize),
    PhotographyPlayerSpot,
    ComputerChair(usize),
    Position(Vector3),
    Pose { position: Vector3, euler: Vector3 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityAnimation {
    SocialSit,
    StudentActivity,
    PlayerSit,
    PlayerIdle,
}

/// The adapter performs these effects in order on the game thread.
/// Animation names are looked up on the actor except PlayerSit (`f02_sit_00`).
#[derive(Clone, Debug, PartialEq)]
pub enum ClubActivityEffect {
    SetDepthOfField(f32),
    StopStudents,
    DisableShoulderCamera,
    SetDramaVantagePosition(Vector3),
    DisableMainCamera,
    SetCameraToClubVantage(ClubType),
    SetCameraPosition(Vector3),
    DisablePracticeMusic,
    ShowCake,
    SetDramaPhaseAndUpdate(i32),
    Place(ActivityActor, ActivityDestination),
    SetClubActivity(ActivityActor, bool),
    SetTalking(ActivityActor, bool),
    SetRoutine(usize, bool),
    SetStopped(usize, bool),
    DisablePlayerMovement,
    SetAudioVolume(usize, f32),
    SetSpeechPlaying(usize, bool),
    HideSmartphone(usize),
    SetAnimationLayer(usize, ActivityAnimation, i32),
    SetAnimationWeight(usize, ActivityAnimation, f32),
    PlayAnimation(ActivityActor, ActivityAnimation),
    CrossFadeAnimation(ActivityActor, ActivityAnimation),
    EnableAnimation(usize),
    ChangeClubwear(ActivityActor),
    SetStudentClubAnimation(usize, &'static str),
    PlayMusicalInstrument(usize),
    StopHearts(usize),
    /// Sample time uniformly from [0, clip length] and speed from [0.9, 1.1].
    /// The engine owns the clip length and random generator.
    RandomizeClubAnimation(usize),
    ChangePlayerSchoolwear(i32),
    ShowGameScreen(usize),
    HideStudent(usize),
    EnableMainAudioListener,
    /// Assign OccultAmbience, enable looping, set volume to zero and play.
    StartOccultAmbience,
    SetPlayerScale(Vector3),
    ShowRitual,
    HideAllCultists,
    ShowCultist(usize),
    /// Set pathfinding target and CurrentDestination to Exit, enable search
    /// and movement, set speed to 1 and DistanceToDestination to 100.
    SendStudentToExit(usize),
    /// Deactivate Clock, Reputation, Heartrate and Watermark.
    HideActivityHud,
    SyncTransforms,
}

impl ClubManager {
    /// Apply these commands before collecting the participant snapshot.
    /// `StopStudents` invokes StudentManager.StopMoving, which can change Alive.
    pub fn prepare_club_activity(&self, memorial_active: bool) -> Vec<ClubActivityEffect> {
        use ClubActivityEffect::*;
        let club = self.club;
        let mut effects = vec![SetDepthOfField(2.0), StopStudents, DisableShoulderCamera];
        if memorial_active {
            effects.push(SetDramaVantagePosition(Vector3::new(-5.8, 2.9, 22.2)));
        }
        effects.extend([DisableMainCamera, SetCameraToClubVantage(club)]);
        if club != ClubType::LightMusic {
            effects.push(DisablePracticeMusic);
        }
        match club {
            ClubType::Cooking => effects.push(ShowCake),
            ClubType::Drama => effects.push(SetDramaPhaseAndUpdate(1)),
            ClubType::Delinquent => {
                effects.push(SetPlayerScale(Vector3::new(0.0001, 0.0001, 0.0001)));
            }
            _ => {}
        }
        effects
    }

    /// Set up participants after the engine applies `prepare_club_activity`.
    /// `update` subsequently fades in the activity window. Both setup calls
    /// preserve Phase, Timer and attendance, as the original does.
    pub fn club_activity(&mut self, input: &ClubActivityInput) -> Vec<ClubActivityEffect> {
        use ActivityActor::{Player, Student};
        use ActivityAnimation::*;
        use ActivityDestination::*;
        use ClubActivityEffect::*;

        let club = self.club;
        let mut effects = Vec::new();

        if matches!(
            club,
            ClubType::Cooking
                | ClubType::Drama
                | ClubType::Occult
                | ClubType::Art
                | ClubType::LightMusic
                | ClubType::MartialArts
                | ClubType::Photography
                | ClubType::Science
                | ClubType::Sports
                | ClubType::Gardening
                | ClubType::Gaming
                | ClubType::Delinquent
                | ClubType::Newspaper
        ) {
            self.id = input.participants.len();
        }

        for (slot, &id) in input.participants.iter().enumerate() {
            let Some(student) = input.world.students.get(&id) else {
                continue;
            };
            // Occult ignores Alive. Delinquents ignore Tranquil.
            if (club != ClubType::Occult && !student.alive)
                || (club != ClubType::Delinquent && input.tranquil_students.contains(&id))
            {
                continue;
            }
            let actor = Student(id);
            match club {
                ClubType::Cooking => {
                    effects.extend([
                        Place(actor, ActivitySpot { club, slot }),
                        SetAnimationLayer(id, SocialSit, 99),
                        PlayAnimation(actor, SocialSit),
                        SetAnimationWeight(id, SocialSit, 1.0),
                        HideSmartphone(id),
                        SetSpeechPlaying(id, true),
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, false),
                        SetAudioVolume(id, 0.1),
                    ]);
                }
                ClubType::Drama => {
                    if !input.memorial_active {
                        effects.push(Place(actor, CurrentDestination));
                    }
                    effects.extend([
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                        SetAudioVolume(id, 0.1),
                    ]);
                }
                ClubType::Occult => effects.push(HideStudent(id)),
                ClubType::Art => {
                    effects.extend([
                        Place(actor, ActivitySpot { club, slot }),
                        SetClubActivity(actor, true),
                        SetSpeechPlaying(id, false),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                    ]);
                    if !input.students_in_clubwear.contains(&id) {
                        effects.push(ChangeClubwear(actor));
                    }
                }
                ClubType::LightMusic => {
                    let animation = match id {
                        52 => Some("f02_guitarPlayA_00"),
                        53 => Some("f02_guitarPlayB_00"),
                        54 => Some("f02_drumsPlay_00"),
                        55 => Some("f02_keysPlay_00"),
                        _ => None,
                    };
                    if let Some(animation) = animation {
                        effects.push(SetStudentClubAnimation(id, animation));
                    }
                    effects.extend([
                        Place(actor, StudentClubSpot(id)),
                        PlayMusicalInstrument(id),
                        SetClubActivity(actor, false),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                        SetStopped(id, false),
                    ]);
                }
                ClubType::MartialArts => {
                    effects.extend([
                        Place(actor, ActivitySpot { club, slot }),
                        EnableAnimation(id),
                        PlayAnimation(actor, StudentActivity),
                        SetClubActivity(actor, true),
                        SetRoutine(id, false),
                        SetAudioVolume(id, 0.1),
                    ]);
                    if !input.students_in_clubwear.contains(&id) {
                        effects.push(ChangeClubwear(actor));
                    }
                }
                ClubType::Photography => {
                    effects.extend([
                        Place(actor, StudentClubSpot(id)),
                        SetAnimationWeight(id, SocialSit, 1.0),
                        HideSmartphone(id),
                        SetClubActivity(actor, true),
                        SetSpeechPlaying(id, true),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                        StopHearts(id),
                    ]);
                }
                ClubType::Science => {
                    if self.eighties {
                        effects.extend([
                            Place(actor, StudentClubSpot(id)),
                            RandomizeClubAnimation(id),
                        ]);
                    } else {
                        effects.push(Place(actor, ActivitySpot { club, slot }));
                    }
                    effects.extend([
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                    ]);
                    if !input.world.eighties && !input.students_in_clubwear.contains(&id) {
                        effects.push(ChangeClubwear(actor));
                    }
                }
                ClubType::Sports | ClubType::Gardening => {
                    effects.extend([
                        Place(actor, CurrentDestination),
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                    ]);
                    if club == ClubType::Gardening {
                        effects.push(SetAudioVolume(id, 0.1));
                    }
                }
                ClubType::Gaming => {
                    effects.extend([
                        Place(actor, CurrentDestination),
                        ShowGameScreen(slot),
                        HideSmartphone(id),
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, false),
                        SetAudioVolume(id, 0.1),
                    ]);
                }
                ClubType::Delinquent => {
                    effects.extend([
                        SendStudentToExit(id),
                        SetTalking(actor, false),
                        SetStopped(id, false),
                    ]);
                }
                ClubType::Newspaper => {
                    effects.extend([
                        Place(actor, StudentClubSpot(id)),
                        SetClubActivity(actor, true),
                        SetTalking(actor, false),
                        SetRoutine(id, true),
                    ]);
                }
                _ => {}
            }
        }

        if matches!(
            club,
            ClubType::Cooking
                | ClubType::Drama
                | ClubType::Art
                | ClubType::LightMusic
                | ClubType::MartialArts
                | ClubType::Science
                | ClubType::Sports
                | ClubType::Gardening
                | ClubType::Gaming
                | ClubType::Newspaper
        ) {
            effects.extend([SetTalking(Player, false), DisablePlayerMovement]);
        } else if club == ClubType::Photography {
            effects.extend([DisablePlayerMovement, SetTalking(Player, false)]);
        }
        if matches!(
            club,
            ClubType::Cooking
                | ClubType::Drama
                | ClubType::Art
                | ClubType::MartialArts
                | ClubType::Photography
                | ClubType::Science
                | ClubType::Sports
                | ClubType::Gardening
                | ClubType::Gaming
        ) {
            effects.push(SetClubActivity(Player, true));
        }

        match club {
            ClubType::Cooking => {
                effects.extend([
                    PlayAnimation(Player, PlayerSit),
                    Place(Player, ActivitySpot { club, slot: 6 }),
                ]);
                if self.eighties && input.world.students.contains_key(&12) {
                    effects.push(Place(Student(12), Position(Vector3::new(72.0, 0.0, 141.5))));
                }
            }
            ClubType::Drama if !input.memorial_active => {
                let (position, yaw) = if input.global_eighties && input.global_week == 4 {
                    effects.push(SetCameraPosition(Vector3::new(20.0, 4.0, 65.0)));
                    (Vector3::new(24.5, 0.0, 72.0), 90.0)
                } else {
                    (Vector3::new(42.0, 1.3775, 72.0), -90.0)
                };
                effects.push(Place(
                    Player,
                    Pose {
                        position,
                        euler: Vector3::new(0.0, yaw, 0.0),
                    },
                ));
            }
            ClubType::Occult => {
                effects.extend([
                    EnableMainAudioListener,
                    StartOccultAmbience,
                    SetPlayerScale(Vector3::new(0.0001, 0.0001, 0.0001)),
                    ShowRitual,
                ]);
                // The original decrements ClubMembers to activate cultists,
                // then calls CheckClub again to restore its result.
                let count = self.check_club(club, &input.world).club_members;
                effects.push(HideAllCultists);
                for index in (1..=count).rev() {
                    effects.push(ShowCultist(index as usize));
                }
            }
            ClubType::Art | ClubType::MartialArts => {
                effects.push(Place(Player, ActivitySpot { club, slot: 5 }));
                if !input.player_in_clubwear {
                    effects.push(ChangeClubwear(Player));
                }
            }
            ClubType::Photography => {
                effects.push(Place(Player, PhotographyPlayerSpot));
                if !input.player_in_clubwear {
                    effects.push(ChangeClubwear(Player));
                }
                effects.push(CrossFadeAnimation(Player, PlayerIdle));
            }
            ClubType::Science => {
                if !self.eighties && !input.player_in_clubwear {
                    effects.push(ChangeClubwear(Player));
                }
            }
            ClubType::Sports => effects.push(ChangePlayerSchoolwear(2)),
            ClubType::Gardening | ClubType::Newspaper => {
                if !input.player_in_clubwear {
                    effects.push(ChangeClubwear(Player));
                }
            }
            ClubType::Gaming => {
                effects.extend([ShowGameScreen(6), Place(Player, ComputerChair(1))]);
            }
            _ => {}
        }
        effects.extend([
            HideActivityHud,
            SetClubActivity(Player, true),
            SyncTransforms,
        ]);
        effects
    }
}
