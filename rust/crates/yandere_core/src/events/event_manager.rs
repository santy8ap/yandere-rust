//! Engine-independent port of `EventManagerScript.cs`.
//!
//! The original drives the scripted conversations between two students
//! (Kokona's rooftop event, Osana's private talks with Raibaru, ...).  It
//! reads and writes many `StudentScript` fields, plays voice clips through
//! Unity and shows subtitles; this port keeps the timing and state machine
//! and exposes the presentation side as [`EventTick`] flags.  Students are
//! represented by [`EventStudent`] snapshots stored in [`EventWorld`], so the
//! whole event can be simulated without an engine.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::math::Vector3;

/// The `StudentScript` fields that `EventManagerScript` reads or writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventStudent {
    pub alive: bool,
    pub enabled: bool,
    pub slave: bool,
    pub indoors: bool,
    pub wet: bool,
    pub meeting: bool,
    pub talking: bool,
    pub routine: bool,
    pub in_event: bool,
    pub private: bool,
    pub distance_to_destination: f32,
    pub can_move: bool,
    pub speed: f32,
    pub witnessed_corpse: bool,
    pub dying: bool,
    pub splashed: bool,
    pub alarmed: bool,
    pub attacked: bool,
    pub struggling: bool,
    pub friend: bool,
    pub focus_on_yandere: bool,
    pub alarm: f32,
    pub position: Vector3,
    /// `StudentScript.Destinations[Phase]`, restored by `EndEvent`.
    pub routine_destination: Vector3,
    /// `StudentScript.CurrentDestination`.
    pub current_destination: Vector3,
    /// `StudentScript.FollowTargetDestination`.
    pub follow_target_destination: Vector3,
}

impl Default for EventStudent {
    fn default() -> Self {
        Self {
            alive: true,
            enabled: true,
            slave: false,
            indoors: false,
            wet: false,
            meeting: false,
            talking: false,
            routine: true,
            in_event: false,
            private: false,
            distance_to_destination: 0.0,
            can_move: true,
            speed: 1.0,
            witnessed_corpse: false,
            dying: false,
            splashed: false,
            alarmed: false,
            attacked: false,
            struggling: false,
            friend: false,
            focus_on_yandere: false,
            alarm: 0.0,
            position: Vector3::ZERO,
            routine_destination: Vector3::ZERO,
            current_destination: Vector3::ZERO,
            follow_target_destination: Vector3::ZERO,
        }
    }
}

/// The external world state read by one `EventManagerScript.Update`.
#[derive(Clone, Debug, PartialEq)]
pub struct EventWorld {
    pub clock_stop_time: bool,
    pub hour_time: f32,
    pub weekday: DayOfWeek,
    pub raibaru_knows_about_stalker: bool,
    /// `StudentManager.Students`, keyed by student ID.
    pub students: BTreeMap<usize, EventStudent>,
    pub yandere_position: Vector3,
    pub learned_rival1_info_2: bool,
    pub offer_help_eavesdropped: bool,
    pub event1: bool,
    pub scheme_stage_411: i32,
}

impl Default for EventWorld {
    fn default() -> Self {
        Self {
            clock_stop_time: false,
            hour_time: 0.0,
            weekday: DayOfWeek::Monday,
            raibaru_knows_about_stalker: false,
            students: BTreeMap::new(),
            yandere_position: Vector3::ZERO,
            learned_rival1_info_2: false,
            offer_help_eavesdropped: false,
            event1: false,
            scheme_stage_411: 0,
        }
    }
}

/// Presentation events produced by [`EventManager::update`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EventTick {
    /// The scripted event just began.
    pub started: bool,
    /// `EndEvent` ran during this update.
    pub ended: bool,
    /// Speech index currently shown, or `None` to clear the subtitle.
    pub subtitle: Option<usize>,
    /// `EventSubtitle.transform.localScale.x`.
    pub subtitle_scale: f32,
    /// `EventClip` index to play.
    pub play_clip: Option<usize>,
    /// `PauseScreen.Hint.QuickID`.
    pub hint_id: Option<i32>,
    pub eavesdropping: bool,
    /// `Jukebox.Dip`.
    pub jukebox_dip: Option<f32>,
    /// The player learned something and an `Info` notification should show.
    pub info_notification: bool,
    /// `LearnedRival1Info[2]` was set.
    pub learned_rival1_info: bool,
    /// New stage for scheme 411.
    pub scheme_stage_411: Option<i32>,
    /// `EventGlobals.Event1` was set.
    pub event1_set: bool,
}

/// Port of the fields and methods of `EventManagerScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventManager {
    /// `EventStudent[1..2]`: resolved student IDs.
    pub event_student: [Option<usize>; 3],
    /// `EventLocation`; index 0 is unused.
    pub event_location: Vec<Vector3>,
    /// `EventClip[i].length`.
    pub event_clip_lengths: Vec<f32>,
    /// `EventSpeaker[i]`: 1 or 2, indexing [`Self::event_student`].
    pub event_speaker: Vec<usize>,
    /// `EventSpeech.Length`.
    pub event_speech_len: usize,
    pub stop_walking: bool,
    pub event_check: bool,
    pub can_happen: bool,
    pub hint_given: bool,
    pub event_on: bool,
    pub suitor: bool,
    pub spoken: bool,
    pub osana: bool,
    pub about_stalker: bool,
    pub start_timer: f32,
    pub timer: f32,
    pub scale: f32,
    pub start_time: f32,
    pub end_time: f32,
    pub event_student1: usize,
    pub event_student2: usize,
    pub event_phase: usize,
    pub osana_id: i32,
    pub enabled: bool,
    pub subtitle_scale: Vector3,
    pub hint_id: Option<i32>,
    pub eavesdropping: bool,
    pub jukebox_dip: f32,
}

impl Default for EventManager {
    fn default() -> Self {
        Self {
            event_student: [None; 3],
            event_location: vec![Vector3::ZERO; 3],
            event_clip_lengths: Vec::new(),
            event_speaker: Vec::new(),
            event_speech_len: 0,
            stop_walking: false,
            event_check: false,
            can_happen: false,
            hint_given: false,
            event_on: false,
            suitor: false,
            spoken: false,
            osana: false,
            about_stalker: false,
            start_timer: 0.0,
            timer: 0.0,
            scale: 0.0,
            start_time: 13.01,
            end_time: 13.5,
            event_student1: 0,
            event_student2: 0,
            event_phase: 0,
            osana_id: 1,
            enabled: true,
            subtitle_scale: Vector3::ZERO,
            hint_id: None,
            eavesdropping: false,
            jukebox_dip: 1.0,
        }
    }
}

impl EventManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `EventManagerScript.Start`.
    ///
    /// The Unity version reads the globals directly; the values are passed in
    /// so the state machine stays testable.
    pub fn start(
        &mut self,
        weekday: DayOfWeek,
        week: i32,
        eighties: bool,
        alphabet_mode: bool,
        mission_mode: bool,
    ) {
        self.subtitle_scale = Vector3::ZERO;

        if weekday == DayOfWeek::Monday && week == 1 {
            self.event_check = true;
        }

        if self.osana_id == 3 {
            if eighties
                || weekday != DayOfWeek::Thursday
                || alphabet_mode
                || mission_mode
                || week > 1
            {
                self.enabled = false;
            } else {
                self.event_check = true;
            }
        }
    }

    /// `EventManagerScript.Update`.
    pub fn update(&mut self, world: &mut EventWorld, delta_time: f32) -> EventTick {
        let mut tick = EventTick::default();

        if !world.clock_stop_time && self.event_check && self.can_happen {
            if world.hour_time > self.start_time + 1.0
                || (self.about_stalker && world.raibaru_knows_about_stalker)
            {
                self.enabled = false;
            } else if world.hour_time > self.start_time {
                self.resolve_student(world, 1);
                self.resolve_student(world, 2);

                if let (Some(id1), Some(id2)) = (self.event_student[1], self.event_student[2]) {
                    let s1 = world.students.get(&id1).cloned();
                    let s2 = world.students.get(&id2).cloned();
                    if let (Some(s1), Some(s2)) = (s1, s2) {
                        let location_1 =
                            self.event_location.get(1).copied().unwrap_or(Vector3::ZERO);
                        let osana_is_close = self.osana_id < 2
                            || (self.osana_id > 1
                                && Vector3::distance(s1.position, location_1) < 1.0);

                        if s1.enabled
                            && !s1.slave
                            && !s2.slave
                            && s1.indoors
                            && !s1.wet
                            && !s1.meeting
                            && !s1.talking
                            && !s2.meeting
                            && osana_is_close
                        {
                            self.start_timer += delta_time;
                            if self.start_timer > 1.0
                                && s1.routine
                                && s2.routine
                                && !s1.in_event
                                && !s2.in_event
                            {
                                self.begin_event(world, &mut tick);
                            }
                        }
                    }
                }
            }
        }

        if !self.event_on {
            tick.eavesdropping = self.eavesdropping;
            tick.jukebox_dip = Some(self.jukebox_dip);
            return tick;
        }

        let id1 = self.event_student[1].unwrap_or(usize::MAX);
        let id2 = self.event_student[2].unwrap_or(usize::MAX);
        let s1 = world.students.get(&id1).cloned().unwrap_or_default();
        let s2 = world.students.get(&id2).cloned().unwrap_or_default();

        let speaker_slot = self
            .event_speaker
            .get(self.event_phase)
            .copied()
            .unwrap_or(1);
        let speaker_id = self
            .event_student
            .get(speaker_slot)
            .copied()
            .flatten()
            .unwrap_or(id1);
        let speaker = world.students.get(&speaker_id).cloned().unwrap_or_default();
        let distance = Vector3::distance(world.yandere_position, speaker.position);

        if world.hour_time > self.end_time
            || s1.witnessed_corpse
            || s2.witnessed_corpse
            || s1.dying
            || s2.dying
            || s1.splashed
            || s2.splashed
            || s1.alarmed
            || s2.alarmed
        {
            self.end_event(world);
            tick.ended = true;
            if s1.alarmed && !s2.attacked && !s2.struggling {
                if let Some(student) = world.students.get_mut(&id2) {
                    student.focus_on_yandere = true;
                    student.alarm = 200.0;
                }
            }
            tick.eavesdropping = self.eavesdropping;
            tick.jukebox_dip = Some(self.jukebox_dip);
            return tick;
        }

        if self.osana {
            if s1.distance_to_destination < 1.0 {
                if let Some(student) = world.students.get_mut(&id2) {
                    student.current_destination =
                        self.event_location.get(2).copied().unwrap_or(Vector3::ZERO);
                }
            } else if let Some(student) = world.students.get_mut(&id2) {
                student.current_destination = s1.follow_target_destination;
            }
        }

        if !s1.can_move && !s1.private {
            if let Some(student) = world.students.get_mut(&id1) {
                student.private = true;
            }
        }

        let location_2 = self.event_location.get(2).copied().unwrap_or(Vector3::ZERO);
        if Vector3::distance(s2.position, location_2) < 1.0 && !s2.can_move && !self.stop_walking {
            self.stop_walking = true;
            if let Some(student) = world.students.get_mut(&id2) {
                student.private = true;
            }
        }

        let location_1 = self.event_location.get(1).copied().unwrap_or(Vector3::ZERO);
        if Vector3::distance(s1.position, location_1) >= 1.0 || s1.can_move || s2.can_move {
            tick.eavesdropping = self.eavesdropping;
            tick.jukebox_dip = Some(self.jukebox_dip);
            return tick;
        }

        if self.osana {
            self.settle_friend(world, delta_time);
        }

        if !self.spoken {
            self.spoken = true;
            tick.play_clip = Some(self.event_phase);
            tick.subtitle = if distance < 10.0 {
                Some(self.event_phase)
            } else {
                None
            };
        } else {
            self.timer += delta_time;
            let clip_length = self
                .event_clip_lengths
                .get(self.event_phase)
                .copied()
                .unwrap_or(0.0);

            tick.subtitle = if self.timer > clip_length {
                None
            } else {
                Some(self.event_phase)
            };

            if world.yandere_position.y < s1.position.y - 1.0 {
                self.subtitle_scale = Vector3::ZERO;
            } else if distance < 10.0 {
                self.scale = ((distance - 10.0) * 0.2).abs().clamp(0.0, 1.0);
                self.jukebox_dip = 1.0 - 0.5 * self.scale;
                self.subtitle_scale = Vector3::new(self.scale, self.scale, self.scale);
            } else {
                self.subtitle_scale = Vector3::ZERO;
            }

            if self.timer > clip_length + 1.0 {
                self.spoken = false;
                self.event_phase += 1;
                self.timer = 0.0;
                tick.subtitle = None;
                if self.event_phase == self.event_speech_len {
                    self.end_event(world);
                    tick.ended = true;
                }
            }

            if !self.suitor
                && world.yandere_position.y > s1.position.y - 1.0
                && self.event_phase == 7
                && distance < 6.0
            {
                if self.event_student1 == 25 {
                    if !world.event1 {
                        world.event1 = true;
                        tick.info_notification = true;
                        tick.event1_set = true;
                    }
                } else if self.osana_id < 2 && !world.learned_rival1_info_2 {
                    tick.info_notification = true;
                    tick.learned_rival1_info = true;
                    world.learned_rival1_info_2 = true;
                    world.offer_help_eavesdropped = true;
                    if world.scheme_stage_411 == 3 {
                        let stage = if s1.friend { 5 } else { 4 };
                        world.scheme_stage_411 = stage;
                        tick.scheme_stage_411 = Some(stage);
                    }
                }
            }
        }

        if self.enabled {
            self.eavesdropping = distance < 3.0;
        }
        tick.eavesdropping = self.eavesdropping;
        tick.subtitle_scale = self.subtitle_scale.x;
        tick.jukebox_dip = Some(self.jukebox_dip);
        tick.hint_id = self.hint_id;
        tick
    }

    /// Resolve `EventStudent[slot]` from `StudentManager.Students`.
    fn resolve_student(&mut self, world: &EventWorld, slot: usize) {
        if self.event_student.get(slot).copied().flatten().is_none() {
            let id = if slot == 1 {
                self.event_student1
            } else {
                self.event_student2
            };
            if world.students.contains_key(&id) {
                self.event_student[slot] = Some(id);
            }
        } else {
            let id = self.event_student[slot].unwrap();
            if !world.students.get(&id).is_some_and(|student| student.alive) {
                self.event_check = false;
                self.enabled = false;
            }
        }
    }

    /// The block that starts the scripted event once both students are ready.
    fn begin_event(&mut self, world: &mut EventWorld, tick: &mut EventTick) {
        let id1 = self.event_student[1].unwrap();
        let id2 = self.event_student[2].unwrap();
        let location_1 = self.event_location.get(1).copied().unwrap_or(Vector3::ZERO);
        let location_2 = self.event_location.get(2).copied().unwrap_or(Vector3::ZERO);

        if let Some(student) = world.students.get_mut(&id1) {
            student.current_destination = location_1;
            student.in_event = true;
        }
        if let Some(student) = world.students.get_mut(&id2) {
            student.in_event = true;
            if !self.osana {
                student.current_destination = location_2;
            }
        }

        if self.osana {
            self.hint_given = true;
            if world.weekday == DayOfWeek::Monday {
                self.hint_id = Some(if self.start_time < 7.3 { 14 } else { 18 });
            }
            if world.weekday == DayOfWeek::Thursday {
                self.hint_id = Some(13);
            }
        }

        self.event_check = false;
        self.event_on = true;
        tick.started = true;
        tick.hint_id = self.hint_id;
    }

    /// `SettleFriend`: move the second student onto their event location.
    fn settle_friend(&mut self, world: &mut EventWorld, delta_time: f32) {
        let Some(id2) = self.event_student[2] else {
            return;
        };
        let target = self.event_location.get(2).copied().unwrap_or(Vector3::ZERO);
        if let Some(student) = world.students.get_mut(&id2) {
            // `StudentScript.MoveTowardsTarget` uses
            // `vector * (Time.deltaTime * 5f / Time.timeScale)`.
            let dx = target.x - student.position.x;
            let dy = target.y - student.position.y;
            let dz = target.z - student.position.z;
            let factor = delta_time * 5.0;
            student.position.x += dx * factor;
            student.position.y += dy * factor;
            student.position.z += dz * factor;
        }
    }

    /// `EventManagerScript.EndEvent`.
    pub fn end_event(&mut self, world: &mut EventWorld) {
        if let Some(id1) = self.event_student[1] {
            if let Some(student) = world.students.get_mut(&id1) {
                student.current_destination = student.routine_destination;
                student.in_event = false;
                student.private = false;
            }
        }

        if let Some(id2) = self.event_student[2] {
            if let Some(student) = world.students.get_mut(&id2) {
                if !student.attacked {
                    student.current_destination = student.routine_destination;
                    student.in_event = false;
                    student.private = false;
                }
            }
        }

        self.jukebox_dip = 1.0;
        self.eavesdropping = false;
        self.event_check = false;
        self.event_on = false;
        self.enabled = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn student(id: usize) -> EventStudent {
        EventStudent {
            position: Vector3::new(id as f32, 0.0, 0.0),
            routine_destination: Vector3::new(id as f32, 0.0, 5.0),
            ..Default::default()
        }
    }

    fn world() -> EventWorld {
        let mut world = EventWorld {
            hour_time: 13.1,
            ..Default::default()
        };
        world.students.insert(1, student(1));
        world.students.insert(2, student(2));
        world
    }

    fn test_manager() -> EventManager {
        let mut manager = EventManager::new();
        manager.can_happen = true;
        manager.event_student1 = 1;
        manager.event_student2 = 2;
        manager.event_location = vec![
            Vector3::ZERO,
            Vector3::new(0.0, 0.0, 10.0),
            Vector3::new(0.0, 0.0, 12.0),
        ];
        manager.event_clip_lengths = vec![1.0; 8];
        manager.event_speaker = vec![1, 2, 1, 2, 1, 2, 1, 2];
        manager.event_speech_len = 8;
        manager
    }

    fn start_event(manager: &mut EventManager, world: &mut EventWorld) -> EventTick {
        manager.start(DayOfWeek::Monday, 1, false, false, false);
        manager.update(world, 1.1)
    }

    #[test]
    fn start_arms_the_event_on_monday_of_week_one() {
        let mut manager = test_manager();
        manager.start(DayOfWeek::Monday, 1, false, false, false);
        assert!(manager.event_check);

        let mut manager = test_manager();
        manager.start(DayOfWeek::Tuesday, 1, false, false, false);
        assert!(!manager.event_check);
    }

    #[test]
    fn osana_id_three_only_runs_on_thursday_of_week_one() {
        let mut manager = test_manager();
        manager.osana_id = 3;
        manager.start(DayOfWeek::Thursday, 1, false, false, false);
        assert!(manager.event_check);
        assert!(manager.enabled);

        let mut manager = test_manager();
        manager.osana_id = 3;
        manager.start(DayOfWeek::Thursday, 1, true, false, false);
        assert!(!manager.enabled);

        let mut manager = test_manager();
        manager.osana_id = 3;
        manager.start(DayOfWeek::Friday, 1, false, false, false);
        assert!(!manager.enabled);
    }

    #[test]
    fn event_starts_after_one_second_and_sets_destinations() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;

        let tick = start_event(&mut manager, &mut world);
        assert!(tick.started);
        assert!(manager.event_on);
        assert!(!manager.event_check);
        assert_eq!(manager.event_student, [None, Some(1), Some(2)]);

        let s1 = &world.students[&1];
        assert_eq!(s1.current_destination, Vector3::new(0.0, 0.0, 10.0));
        assert!(s1.in_event);
        let s2 = &world.students[&2];
        assert_eq!(s2.current_destination, Vector3::new(0.0, 0.0, 12.0));
        assert!(s2.in_event);
    }

    #[test]
    fn event_ends_after_the_end_time_and_restores_routine_destinations() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;
        start_event(&mut manager, &mut world);

        world.hour_time = 13.6;
        let tick = manager.update(&mut world, 0.1);

        assert!(tick.ended);
        assert!(!manager.event_on);
        assert!(!manager.enabled);
        assert_eq!(
            world.students[&1].current_destination,
            Vector3::new(1.0, 0.0, 5.0)
        );
        assert_eq!(
            world.students[&2].current_destination,
            Vector3::new(2.0, 0.0, 5.0)
        );
        assert!(!world.students[&1].in_event);
        assert!(!world.students[&2].in_event);
    }

    #[test]
    fn alarmed_student_makes_their_partner_focus_on_yandere() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;
        start_event(&mut manager, &mut world);

        world.students.get_mut(&1).unwrap().alarmed = true;
        manager.update(&mut world, 0.1);

        let s2 = &world.students[&2];
        assert!(s2.focus_on_yandere);
        assert_eq!(s2.alarm, 200.0);
    }

    #[test]
    fn speech_advances_after_clip_length_plus_one_second() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;
        start_event(&mut manager, &mut world);

        // Put both students on their marks so the speech phase can start.
        world.students.get_mut(&1).unwrap().position = Vector3::new(0.0, 0.0, 10.0);
        world.students.get_mut(&2).unwrap().position = Vector3::new(0.0, 0.0, 12.0);
        world.students.get_mut(&1).unwrap().can_move = false;
        world.students.get_mut(&2).unwrap().can_move = false;
        world.yandere_position = Vector3::new(0.0, 0.0, 9.0);

        let tick = manager.update(&mut world, 0.1);
        assert_eq!(tick.play_clip, Some(0));
        assert_eq!(tick.subtitle, Some(0));
        assert!(manager.spoken);

        let tick = manager.update(&mut world, 0.5);
        assert_eq!(tick.subtitle, Some(0));
        assert_eq!(manager.event_phase, 0);

        // The subtitle disappears once the clip ends, but the phase only
        // advances after `clip length + 1` second.
        let tick = manager.update(&mut world, 1.0);
        assert_eq!(tick.subtitle, None);
        assert_eq!(manager.event_phase, 0);

        let tick = manager.update(&mut world, 0.6);
        assert_eq!(tick.subtitle, None);
        assert_eq!(manager.event_phase, 1);
        assert!(!manager.spoken);
        assert!(!tick.ended);
    }

    #[test]
    fn eavesdropping_starts_when_the_player_is_close() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;
        start_event(&mut manager, &mut world);

        world.students.get_mut(&1).unwrap().position = Vector3::new(0.0, 0.0, 10.0);
        world.students.get_mut(&2).unwrap().position = Vector3::new(0.0, 0.0, 12.0);
        world.students.get_mut(&1).unwrap().can_move = false;
        world.students.get_mut(&2).unwrap().can_move = false;
        world.yandere_position = Vector3::new(0.0, 0.0, 9.0);

        manager.update(&mut world, 0.1);
        assert!(manager.eavesdropping);
    }

    #[test]
    fn phase_seven_marks_the_osana_scheme_when_the_player_listens() {
        let mut manager = test_manager();
        let mut world = world();
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;
        start_event(&mut manager, &mut world);

        world.students.get_mut(&1).unwrap().position = Vector3::new(0.0, 0.0, 10.0);
        world.students.get_mut(&2).unwrap().position = Vector3::new(0.0, 0.0, 12.0);
        world.students.get_mut(&1).unwrap().can_move = false;
        world.students.get_mut(&2).unwrap().can_move = false;
        world.students.get_mut(&1).unwrap().friend = true;
        world.yandere_position = Vector3::new(0.0, 0.0, 9.0);
        world.scheme_stage_411 = 3;

        manager.spoken = true;
        manager.event_phase = 7;
        manager.timer = 0.0;
        let tick = manager.update(&mut world, 0.1);

        assert!(tick.info_notification);
        assert!(tick.learned_rival1_info);
        assert_eq!(tick.scheme_stage_411, Some(5));
        assert!(world.learned_rival1_info_2);
        assert!(world.offer_help_eavesdropped);
        assert_eq!(world.scheme_stage_411, 5);
    }

    #[test]
    fn stalker_knowledge_disables_the_event() {
        let mut manager = test_manager();
        manager.about_stalker = true;
        let mut world = world();
        world.raibaru_knows_about_stalker = true;
        manager.start(DayOfWeek::Monday, 1, false, false, false);

        manager.update(&mut world, 0.1);
        assert!(!manager.enabled);
    }

    #[test]
    fn clock_stop_time_prevents_the_event_from_starting() {
        let mut manager = test_manager();
        let mut world = world();
        world.clock_stop_time = true;
        world.students.get_mut(&1).unwrap().indoors = true;
        world.students.get_mut(&2).unwrap().indoors = true;

        let tick = start_event(&mut manager, &mut world);
        assert!(!tick.started);
        assert!(!manager.event_on);
    }
}
