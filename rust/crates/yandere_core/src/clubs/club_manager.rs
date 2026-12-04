//! Engine-independent port of `ClubManagerScript.cs`.
//!
//! The original manager owns the club roster checks (members, dead or missing
//! leaders, grudges), the after-school activity phase machine and the club
//! benefits that unlock special interactions.  Unity scene objects, prompts
//! and audio sources are replaced by [`ClubBenefit`] flags and
//! [`ClubUpdateTick`] values that the Bevy layer can apply.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::enums::ClubType;
use crate::globals::{
    challenge_globals, club_globals, date_globals, difficulty_globals, game_globals,
    student_globals,
};

/// `ClubArray` is indexed `1..15`; index 0 is unused.
pub const CLUB_ARRAY_LEN: usize = 16;

/// The custom "scheme failed" style reminder texts shown at 5:00 PM.
pub const CLUB_REMINDER_TEXTS: [&str; 3] = [
    "unless you attend a club activity today!",
    "You will be kicked out of the club you joined",
    "You haven't attended club activities this week!",
];

/// `StudentManager.Students[id]` data used by `CheckClub` / `CheckGrudge`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClubStudent {
    pub alive: bool,
    pub ragdoll_disposed: bool,
    pub grudge: bool,
    /// `StudentScript.GetComponent<AudioSource>().volume`.
    pub audio_volume: f32,
}

impl Default for ClubStudent {
    fn default() -> Self {
        Self {
            alive: true,
            ragdoll_disposed: false,
            grudge: false,
            audio_volume: 1.0,
        }
    }
}

/// The `StudentManager` state that is not part of `StudentGlobals`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClubWorld {
    /// `StudentManager.Week`.
    pub week: i32,
    /// `StudentManager.Eighties`.
    pub eighties: bool,
    pub students: BTreeMap<usize, ClubStudent>,
    /// `TranqCase.VictimClubType`.
    pub tranq_victim_club: ClubType,
    /// `TranqCase.VictimID`.
    pub tranq_victim_id: usize,
    /// `Yandere.Club`.
    pub yandere_club: ClubType,
}

impl Default for ClubWorld {
    fn default() -> Self {
        Self {
            week: 1,
            eighties: false,
            students: BTreeMap::new(),
            tranq_victim_club: ClubType::None,
            tranq_victim_id: 0,
            yandere_club: ClubType::None,
        }
    }
}

/// Result of `ClubManagerScript.CheckClub`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubCheckResult {
    pub club_members: i32,
    pub leader_dead: bool,
    pub leader_missing: bool,
    pub leader_ashamed: bool,
    pub club_ids: Vec<usize>,
    /// `CheckClub(Gaming)` returns early in the 80s mode.
    pub skipped: bool,
}

/// Result of `ClubManagerScript.CheckGrudge`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubGrudgeResult {
    pub leader_grudge: bool,
    pub club_grudge: bool,
    pub club_ids: Vec<usize>,
}

/// Presentation flags returned by `ActivateClubBenefit` / `DeactivateClubBenefit`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubBenefit {
    pub feed_list: bool,
    pub refrigerator: bool,
    pub masks: bool,
    pub gloves: bool,
    pub candle_suspicious: Option<bool>,
    pub occult_robe: bool,
    pub cleaning_not_suspicious: Option<f32>,
    pub container: bool,
    pub weapon_bag: bool,
    pub school_manga: bool,
    pub viewfinder: bool,
    pub emergency_shower: bool,
    pub blood_cleaner: bool,
    pub acid_vats: bool,
    pub club_speed_bonus: Option<f32>,
    pub shed_unlocked: Option<bool>,
    pub padlock: Option<bool>,
    pub computer_games: bool,
    pub typewriter: bool,
    /// `Yandere.Club` after the call, when the original changes it.
    pub club_after: Option<ClubType>,
    pub update_perception: bool,
    pub update_booths: bool,
    pub drop_container: bool,
    pub suspicion_check: bool,
}

/// Input for `ClubManagerScript.Start`.
#[derive(Clone, Debug)]
pub struct ClubStartInput {
    pub no_bag: bool,
    pub no_case: bool,
    pub eighties: bool,
    pub weekday: DayOfWeek,
    pub club: ClubType,
    pub activities_attended: i32,
}

impl Default for ClubStartInput {
    fn default() -> Self {
        Self {
            no_bag: false,
            no_case: false,
            eighties: false,
            weekday: DayOfWeek::Monday,
            club: ClubType::None,
            activities_attended: 0,
        }
    }
}

/// Result of `ClubManagerScript.Start`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubStartTick {
    pub closed_clubs: i32,
    pub no_club_meeting: bool,
    /// `ClubArray[2]` is closed: the hiding spots become hangouts and
    /// `SleuthPhase` becomes 3.
    pub drama_closed: bool,
    /// `ClubArray[11]` is closed: the gaming club paper is hidden.
    pub gaming_closed: bool,
    pub club_activity_reminder: bool,
}

/// Input for `ClubManagerScript.Update`.
#[derive(Clone, Debug)]
pub struct ClubUpdateInput {
    pub delta_time: f32,
    pub hour_time: f32,
    pub xbox_a: bool,
    /// `ClubWindow.ActivityWindow.localScale.x`.
    pub window_scale: f32,
    /// `MyAudio.clip.length` for the martial arts motivational quote. The
    /// adapter selects a quote before ClubPhase 0 and plays that same clip
    /// when `play_martial_arts_quote` is emitted.
    pub martial_arts_quote_length: f32,
    /// `Club6Students`.
    pub martial_arts_students: Vec<usize>,
    /// `Students[ID] != null && !Students[ID].Tranquil` for each index.
    pub martial_arts_audible: Vec<bool>,
}

impl Default for ClubUpdateInput {
    fn default() -> Self {
        Self {
            delta_time: 0.0,
            hour_time: 0.0,
            xbox_a: false,
            window_scale: 0.0,
            martial_arts_quote_length: 0.0,
            martial_arts_students: Vec::new(),
            martial_arts_audible: Vec::new(),
        }
    }
}

/// Result of `ClubManagerScript.Update`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClubUpdateTick {
    pub phase: i32,
    pub club_phase: i32,
    pub activities_attended: i32,
    pub performing_activity: bool,
    pub activity_window_active: bool,
    pub prompt_show: bool,
    pub activity_label: Option<ClubType>,
    /// Call `Portal.EndFinalEvents` when the activity window first opens.
    pub end_final_events: bool,
    /// Assign and play the selected motivational quote on this frame.
    pub play_martial_arts_quote: bool,
    pub update_reputation: bool,
    pub enable_police_darkness: bool,
    pub police_club_activity: bool,
    pub police_fade_out: bool,
    pub notifications: Vec<&'static str>,
    pub club_effect: bool,
    pub time_limit: f32,
    pub occult_audio_volume: Option<f32>,
    /// Student IDs whose audio volume should be reset to 1.
    pub martial_arts_volume_reset: Vec<usize>,
}

/// Port of `ClubManagerScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClubManager {
    pub no_bag: bool,
    pub eighties: bool,
    /// `Club`: the club whose activity is currently being performed.
    pub club: ClubType,
    /// `Phase`: 1 = fade in, 2 = activity window, 3 = fade out.
    pub phase: i32,
    /// `ClubPhase`: extra phase used by the martial arts activity.
    pub club_phase: i32,
    pub time_limit: f32,
    pub timer: f32,
    pub activities_attended: i32,
    pub club_activity_reminder: bool,
    pub id: usize,
    pub leader_missing: bool,
    pub leader_dead: bool,
    pub leader_ashamed: bool,
    pub club_members: i32,
    pub leader_grudge: bool,
    pub club_grudge: bool,
    pub club_ids: Vec<usize>,
    /// `ClubArray`, indexed like the original (index 0 unused).
    pub club_array: Vec<ClubType>,
    pub clubs_kicked_from: Vec<bool>,
    pub quit_club: Vec<bool>,
    /// `Darkness.color.a`.
    pub darkness_alpha: f32,
    /// `ClubWindow.ActivityWindow.localScale.x`.
    pub activity_window_scale: f32,
    /// `ClubWindow.PerformingActivity`.
    pub performing_activity: bool,
    /// `ClubEffect` from the martial arts activity.
    pub club_effect: bool,
    /// `Masks.Length`.
    pub masks_len: usize,
    /// `Club1IDs` ... `Club15IDs`, indexed by club number.
    pub club_id_lists: Vec<Vec<usize>>,
}

impl Default for ClubManager {
    fn default() -> Self {
        Self {
            no_bag: false,
            eighties: false,
            club: ClubType::None,
            phase: 1,
            club_phase: 0,
            time_limit: 0.0,
            timer: 0.0,
            activities_attended: 0,
            club_activity_reminder: false,
            id: 0,
            leader_missing: false,
            leader_dead: false,
            leader_ashamed: false,
            club_members: 0,
            leader_grudge: false,
            club_grudge: false,
            club_ids: Vec::new(),
            club_array: default_club_array(),
            clubs_kicked_from: vec![false; CLUB_ARRAY_LEN],
            quit_club: vec![false; CLUB_ARRAY_LEN],
            darkness_alpha: 1.0,
            activity_window_scale: 0.0,
            performing_activity: false,
            club_effect: false,
            masks_len: 0,
            club_id_lists: vec![Vec::new(); CLUB_ARRAY_LEN],
        }
    }
}

/// The scene's `ClubArray`, in `ClubType` order.
pub fn default_club_array() -> Vec<ClubType> {
    vec![
        ClubType::None,
        ClubType::Cooking,
        ClubType::Drama,
        ClubType::Occult,
        ClubType::Art,
        ClubType::LightMusic,
        ClubType::MartialArts,
        ClubType::Photography,
        ClubType::Science,
        ClubType::Sports,
        ClubType::Gardening,
        ClubType::Gaming,
        ClubType::Council,
        ClubType::Bully,
        ClubType::Delinquent,
        ClubType::Newspaper,
    ]
}

impl ClubManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ClubManagerScript.Start`.
    pub fn start(&mut self, input: &ClubStartInput) -> ClubStartTick {
        self.no_bag = input.no_bag || input.no_case;
        self.eighties = input.eighties;
        self.club = input.club;
        self.activities_attended = input.activities_attended;
        self.activity_window_scale = 0.0;

        self.learn_kicked_clubs();

        let mut tick = ClubStartTick::default();
        let mut closed = 0;
        self.id = 1;
        while self.id < self.club_array.len() {
            let club = self.club_array[self.id];
            if club_globals::get_club_closed(club) {
                closed += 1;
            }
            if club_globals::get_quit_club(club) {
                self.quit_club[self.id] = true;
            }
            self.id += 1;
        }

        tick.closed_clubs = closed;
        tick.no_club_meeting = closed > 10;
        tick.drama_closed = self
            .club_array
            .get(2)
            .is_some_and(|club| club_globals::get_club_closed(*club));
        tick.gaming_closed = self
            .club_array
            .get(11)
            .is_some_and(|club| club_globals::get_club_closed(*club));
        tick.club_activity_reminder = input.club != ClubType::None
            && input.weekday == DayOfWeek::Friday
            && input.activities_attended == 0;

        self.club_activity_reminder = tick.club_activity_reminder;
        tick
    }

    /// `ClubManagerScript.Start` reading the real save globals.
    pub fn start_from_globals(&mut self) -> ClubStartTick {
        let input = ClubStartInput {
            no_bag: challenge_globals::no_bag(),
            no_case: difficulty_globals::no_case(),
            eighties: game_globals::eighties(),
            weekday: date_globals::weekday(),
            club: club_globals::club(),
            activities_attended: club_globals::activities_attended(),
        };
        self.start(&input)
    }

    /// `ClubManagerScript.Update`.
    pub fn update(&mut self, input: &ClubUpdateInput) -> ClubUpdateTick {
        let mut tick = ClubUpdateTick {
            phase: self.phase,
            club_phase: self.club_phase,
            activities_attended: self.activities_attended,
            performing_activity: self.performing_activity,
            ..Default::default()
        };

        if self.club != ClubType::None {
            if self.phase == 1 {
                self.darkness_alpha =
                    crate::math::move_towards(self.darkness_alpha, 0.0, input.delta_time);
            }

            if self.darkness_alpha < 0.0001 {
                if self.phase == 1 {
                    self.performing_activity = true;
                    self.activities_attended += 1;
                    self.phase += 1;
                    tick.prompt_show = true;
                    tick.activity_window_active = true;
                    tick.activity_label = Some(self.club);
                    tick.end_final_events = true;
                } else if self.phase == 2 {
                    if input.window_scale > 0.9 {
                        if self.club == ClubType::MartialArts {
                            if self.club_phase == 0 {
                                self.club_effect = true;
                                tick.play_martial_arts_quote = true;
                                self.club_phase += 1;
                                self.time_limit = input.martial_arts_quote_length;
                            } else if self.club_phase == 1 {
                                self.timer += input.delta_time;
                                if self.timer > self.time_limit {
                                    for (index, student_id) in
                                        input.martial_arts_students.iter().enumerate()
                                    {
                                        // The original checks Students[ID], not
                                        // Students[Club6Students[ID]].
                                        if input
                                            .martial_arts_audible
                                            .get(index)
                                            .copied()
                                            .unwrap_or(false)
                                        {
                                            tick.martial_arts_volume_reset.push(*student_id);
                                        }
                                    }
                                    self.club_phase += 1;
                                }
                            }
                        }
                        if input.xbox_a {
                            self.performing_activity = false;
                            tick.prompt_show = false;
                            self.phase += 1;
                        }
                    }
                } else if input.window_scale < 0.1 {
                    tick.update_reputation = true;
                    tick.enable_police_darkness = true;
                    tick.police_club_activity = false;
                    tick.police_fade_out = true;
                }
            }

            if self.club == ClubType::Occult {
                tick.occult_audio_volume = Some(1.0 - self.darkness_alpha);
            }
        }

        if self.club_activity_reminder && input.hour_time >= 17.0 {
            tick.notifications.extend(CLUB_REMINDER_TEXTS);
            self.club_activity_reminder = false;
        }

        tick.phase = self.phase;
        tick.club_phase = self.club_phase;
        tick.activities_attended = self.activities_attended;
        tick.performing_activity = self.performing_activity;
        tick.club_effect = self.club_effect;
        tick.time_limit = self.time_limit;
        tick
    }

    /// `ClubManagerScript.CheckClub`.
    pub fn check_club(&mut self, check: ClubType, world: &ClubWorld) -> ClubCheckResult {
        if check == ClubType::Gaming && world.eighties {
            return ClubCheckResult {
                club_members: self.club_members,
                leader_dead: self.leader_dead,
                leader_missing: self.leader_missing,
                leader_ashamed: self.leader_ashamed,
                club_ids: self.club_ids.clone(),
                skipped: true,
            };
        }

        self.club_ids = self.ids_for(check, world);
        self.leader_missing = false;
        self.leader_dead = false;
        self.club_members = 0;

        for id in 1..self.club_ids.len() {
            let student_id = self.club_ids[id];
            if !student_globals::get_student_arrested(student_id as i32)
                && !student_globals::get_student_expelled(student_id as i32)
                && student_globals::get_student_reputation(student_id as i32) > -100
            {
                self.club_members += 1;
            }
        }

        if !world.eighties && check == ClubType::Cooking && world.students.contains_key(&12) {
            self.club_members += 1;
        }
        if world.tranq_victim_club == check {
            self.club_members -= 1;
        }

        for id in 1..self.club_ids.len() {
            let student_id = self.club_ids[id];
            match world.students.get(&student_id) {
                None => self.club_members -= 1,
                Some(student) if !student.alive => self.club_members -= 1,
                Some(_) => {}
            }
        }

        if world.yandere_club == check {
            self.club_members += 1;
        }
        self.id = self.club_ids.len().max(1);
        if check == ClubType::LightMusic && self.club_members < 5 {
            self.leader_ashamed = true;
        }

        if let Some(leader) = self.leader_id(check, world) {
            let dead = student_globals::get_student_dead(leader as i32)
                || student_globals::get_student_dying(leader as i32)
                || student_globals::get_student_arrested(leader as i32)
                || student_globals::get_student_reputation(leader as i32) <= -100
                || world
                    .students
                    .get(&leader)
                    .is_some_and(|student| !student.alive && !student.ragdoll_disposed);
            if dead {
                self.leader_dead = true;
            }

            let missing = student_globals::get_student_missing(leader as i32)
                || student_globals::get_student_kidnapped(leader as i32)
                || world.tranq_victim_id == leader
                || world
                    .students
                    .get(&leader)
                    .is_some_and(|student| !student.alive && student.ragdoll_disposed);
            if missing {
                self.leader_missing = true;
            }

            if check == ClubType::Cooking
                && leader == 12
                && (self.leader_dead || self.leader_missing)
                && world.students.get(&21).is_some_and(|student| student.alive)
            {
                self.leader_dead = false;
                self.leader_missing = false;
            }

            if !self.leader_dead
                && !self.leader_missing
                && check == ClubType::LightMusic
                && (student_globals::get_student_reputation(51) as f64) < -33.33333
            {
                self.leader_ashamed = true;
            }
        }

        ClubCheckResult {
            club_members: self.club_members,
            leader_dead: self.leader_dead,
            leader_missing: self.leader_missing,
            leader_ashamed: self.leader_ashamed,
            club_ids: self.club_ids.clone(),
            skipped: false,
        }
    }

    /// `ClubManagerScript.CheckGrudge`.
    pub fn check_grudge(&mut self, check: ClubType, world: &ClubWorld) -> ClubGrudgeResult {
        // CheckGrudge always uses the configured roster, including Cooking.
        if matches!(check, ClubType::Cooking | ClubType::Drama | ClubType::Occult
            | ClubType::Art | ClubType::LightMusic | ClubType::MartialArts
            | ClubType::Photography | ClubType::Science | ClubType::Sports
            | ClubType::Gardening | ClubType::Gaming | ClubType::Delinquent
            | ClubType::Newspaper)
        {
            self.club_ids = self.club_id_lists.get(check as usize).cloned().unwrap_or_default();
        }
        self.leader_grudge = false;
        self.club_grudge = false;

        for id in 1..self.club_ids.len() {
            let student_id = self.club_ids[id];
            if world.students.contains_key(&student_id)
                && student_globals::get_student_grudge(student_id as i32)
            {
                self.club_grudge = true;
            }
        }

        self.id = self.club_ids.len().max(1);
        let leader = if check == ClubType::Cooking {
            Some(21)
        } else {
            self.leader_id(check, world)
        };
        self.leader_grudge = leader
            .and_then(|id| world.students.get(&id))
            .is_some_and(|student| student.grudge);

        ClubGrudgeResult {
            leader_grudge: self.leader_grudge,
            club_grudge: self.club_grudge,
            club_ids: self.club_ids.clone(),
        }
    }

    /// `ClubManagerScript.ActivateClubBenefit`.
    pub fn activate_club_benefit(
        &self,
        yandere_club: ClubType,
        armed: bool,
        cooking_event_active: bool,
    ) -> ClubBenefit {
        let mut benefit = ClubBenefit::default();

        match yandere_club {
            ClubType::Cooking => {
                benefit.feed_list = true;
                if !cooking_event_active {
                    benefit.refrigerator = true;
                }
            }
            ClubType::Drama => {
                benefit.masks = true;
                benefit.gloves = true;
            }
            ClubType::Occult => {
                benefit.update_perception = true;
                benefit.candle_suspicious = Some(false);
                benefit.occult_robe = true;
            }
            ClubType::Art => {
                benefit.cleaning_not_suspicious = Some(2_147_483_600.0);
                benefit.update_booths = true;
            }
            ClubType::LightMusic => {
                benefit.container = true;
                if self.no_bag {
                    benefit.weapon_bag = true;
                }
            }
            ClubType::MartialArts => {
                benefit.update_booths = true;
            }
            ClubType::Photography => {
                if self.eighties {
                    benefit.viewfinder = true;
                } else {
                    benefit.school_manga = true;
                }
            }
            ClubType::Science => {
                benefit.emergency_shower = true;
                benefit.blood_cleaner = true;
                benefit.acid_vats = true;
                benefit.update_booths = true;
            }
            ClubType::Sports => {
                benefit.club_speed_bonus = Some(1.0);
                if armed {
                    benefit.suspicion_check = true;
                }
            }
            ClubType::Gardening => {
                benefit.shed_unlocked = Some(true);
                benefit.padlock = Some(false);
                if armed {
                    benefit.suspicion_check = true;
                }
            }
            ClubType::Gaming => {
                benefit.computer_games = true;
            }
            ClubType::Newspaper => {
                benefit.typewriter = true;
            }
            ClubType::Delinquent if self.no_bag => {
                benefit.weapon_bag = true;
            }
            _ => {}
        }

        benefit
    }

    /// `ClubManagerScript.DeactivateClubBenefit`.
    pub fn deactivate_club_benefit(
        &self,
        yandere_club: ClubType,
        armed: bool,
        shed_key: bool,
        container_present: bool,
    ) -> ClubBenefit {
        let mut benefit = ClubBenefit::default();

        match yandere_club {
            ClubType::Cooking => {
                benefit.feed_list = false;
                benefit.refrigerator = false;
            }
            ClubType::Drama => {
                benefit.masks = false;
                benefit.gloves = false;
            }
            ClubType::Occult => {
                benefit.club_after = Some(ClubType::None);
                benefit.update_perception = true;
                benefit.candle_suspicious = Some(true);
                benefit.occult_robe = false;
            }
            ClubType::Art => {
                benefit.cleaning_not_suspicious = Some(0.0);
            }
            ClubType::LightMusic => {
                benefit.container = false;
                if self.no_bag && container_present {
                    benefit.drop_container = true;
                    benefit.weapon_bag = false;
                }
            }
            ClubType::MartialArts => {
                // The original returns early and leaves the booth benefit on.
            }
            ClubType::Photography => {
                if self.eighties {
                    benefit.viewfinder = false;
                } else {
                    benefit.school_manga = false;
                }
            }
            ClubType::Science => {
                benefit.emergency_shower = false;
                benefit.blood_cleaner = false;
                benefit.acid_vats = false;
            }
            ClubType::Sports => {
                benefit.club_speed_bonus = Some(0.0);
                if armed {
                    benefit.club_after = Some(ClubType::None);
                    benefit.suspicion_check = true;
                }
            }
            ClubType::Gardening => {
                if !shed_key {
                    benefit.shed_unlocked = Some(false);
                    benefit.padlock = Some(true);
                }
                if armed {
                    benefit.club_after = Some(ClubType::None);
                    benefit.suspicion_check = true;
                }
            }
            ClubType::Gaming => {
                benefit.computer_games = false;
            }
            ClubType::Newspaper => {
                benefit.typewriter = false;
            }
            ClubType::Delinquent if self.no_bag && container_present => {
                benefit.drop_container = true;
                benefit.weapon_bag = false;
            }
            _ => {}
        }

        benefit
    }

    /// `ClubManagerScript.UpdateMasks`.
    ///
    /// Returns `HideButton[0]` for every mask slot after index 0.
    pub fn update_masks(&self, mask_equipped: bool) -> Vec<bool> {
        vec![mask_equipped; self.masks_len.saturating_sub(1)]
    }

    /// `ClubManagerScript.UpdateQuitClubs`.
    ///
    /// Returns the number of clubs that were persisted as quit this frame.
    pub fn update_quit_clubs(&mut self, yandere_club_activity: bool) -> i32 {
        let mut quit = 0;
        for id in 1..self.club_array.len() {
            let club = self.club_array[id];
            if self.quit_club.get(id).copied().unwrap_or(false)
                && !club_globals::get_quit_club(club)
            {
                club_globals::set_quit_club(club, true);
                self.activities_attended = 0;
                if yandere_club_activity {
                    self.activities_attended += 1;
                }
                quit += 1;
            }
        }
        quit
    }

    /// `ClubManagerScript.LearnKickedClubs`.
    pub fn learn_kicked_clubs(&mut self) {
        for id in 1..self.club_array.len() {
            let club = self.club_array[id];
            if club_globals::get_club_kicked(club) {
                if let Some(slot) = self.clubs_kicked_from.get_mut(id) {
                    *slot = true;
                }
            }
        }
    }

    /// `ClubManagerScript.UpdateKickedClubs`.
    pub fn update_kicked_clubs(&mut self) {
        for id in 1..self.club_array.len() {
            if self.clubs_kicked_from.get(id).copied().unwrap_or(false) {
                let club = self.club_array[id];
                club_globals::set_club_kicked(club, true);
            }
        }
    }

    /// The `ClubIDs` array selected by `CheckClub` / `CheckGrudge`.
    fn ids_for(&self, check: ClubType, world: &ClubWorld) -> Vec<usize> {
        let index = check as usize;
        if check == ClubType::Cooking
            && !world.eighties
            && world.week > 1
            && world.students.contains_key(&12)
        {
            return vec![0, 21, 22, 23, 24, 25, 12];
        }
        self.club_id_lists.get(index).cloned().unwrap_or_default()
    }

    /// The leader student ID selected by `CheckClub`.
    fn leader_id(&self, check: ClubType, world: &ClubWorld) -> Option<usize> {
        match check {
            ClubType::Cooking => {
                if !world.eighties && world.week > 1 && world.students.contains_key(&12) {
                    Some(12)
                } else {
                    Some(21)
                }
            }
            ClubType::Drama => Some(26),
            ClubType::Occult => Some(31),
            ClubType::Gaming | ClubType::Newspaper => Some(36),
            ClubType::Art => Some(41),
            ClubType::MartialArts => Some(46),
            ClubType::LightMusic => Some(51),
            ClubType::Photography => Some(56),
            ClubType::Science => Some(61),
            ClubType::Sports => Some(66),
            ClubType::Gardening => Some(71),
            ClubType::Delinquent => Some(76),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::game_globals;
    use crate::prefs;

    fn fresh() -> ClubManager {
        prefs::reset();
        game_globals::set_profile(1);
        ClubManager::new()
    }

    fn cooking_world() -> ClubWorld {
        let mut world = ClubWorld::default();
        for id in 21..=25 {
            world.students.insert(id, ClubStudent::default());
        }
        world.yandere_club = ClubType::Cooking;
        world
    }

    #[test]
    fn check_club_counts_members_and_detects_a_dead_leader() {
        let mut manager = fresh();
        manager.club_id_lists[1] = vec![0, 21, 22, 23, 24, 25];
        let mut world = cooking_world();

        let result = manager.check_club(ClubType::Cooking, &world);
        assert_eq!(result.club_members, 6); // five members + the player
        assert!(!result.leader_dead);

        student_globals::set_student_dead(21, true);
        world.students.get_mut(&21).unwrap().alive = false;
        let result = manager.check_club(ClubType::Cooking, &world);
        assert_eq!(result.club_members, 5);
        assert!(result.leader_dead);
    }

    #[test]
    fn cooking_switches_to_amai_after_week_one_and_falls_back_to_shoku() {
        let mut manager = fresh();
        manager.club_id_lists[1] = vec![0, 21, 22, 23, 24, 25];
        let mut world = cooking_world();
        world.week = 2;
        world.students.insert(12, ClubStudent::default());
        world.students.get_mut(&21).unwrap().alive = true;

        student_globals::set_student_dead(12, true);
        world.students.get_mut(&12).unwrap().alive = false;

        let result = manager.check_club(ClubType::Cooking, &world);
        assert!(!result.leader_dead);
        assert!(!result.leader_missing);
        assert!(result.club_ids.contains(&12));
    }

    #[test]
    fn check_grudge_flags_the_club_and_its_leader() {
        let mut manager = fresh();
        manager.club_id_lists[2] = vec![0, 26, 27, 28, 29, 30];
        let mut world = ClubWorld::default();
        for id in 26..=30 {
            world.students.insert(id, ClubStudent::default());
        }

        student_globals::set_student_grudge(27, true);
        let result = manager.check_grudge(ClubType::Drama, &world);
        assert!(result.club_grudge);
        assert!(!result.leader_grudge);

        world.students.get_mut(&26).unwrap().grudge = true;
        let result = manager.check_grudge(ClubType::Drama, &world);
        assert!(result.leader_grudge);
    }

    #[test]
    fn start_reads_closed_and_quit_clubs() {
        let mut manager = fresh();
        club_globals::set_club_closed(ClubType::Cooking, true);
        club_globals::set_club_closed(ClubType::Gaming, true);
        club_globals::set_quit_club(ClubType::Drama, true);
        club_globals::set_club_kicked(ClubType::Art, true);

        let tick = manager.start(&ClubStartInput {
            weekday: DayOfWeek::Friday,
            club: ClubType::Cooking,
            ..Default::default()
        });

        assert_eq!(tick.closed_clubs, 2);
        assert!(!tick.no_club_meeting);
        assert!(tick.gaming_closed);
        assert!(tick.club_activity_reminder);
        assert!(manager.quit_club[2]);
        assert!(manager.clubs_kicked_from[4]);
    }

    #[test]
    fn activity_phase_machine_increments_and_fades_out() {
        let mut manager = fresh();
        manager.club = ClubType::Cooking;

        let tick = manager.update(&ClubUpdateInput {
            delta_time: 0.5,
            ..Default::default()
        });
        assert_eq!(tick.phase, 1);
        assert_eq!(manager.darkness_alpha, 0.5);

        let tick = manager.update(&ClubUpdateInput {
            delta_time: 1.0,
            ..Default::default()
        });
        assert_eq!(tick.phase, 2);
        assert_eq!(tick.activities_attended, 1);
        assert!(tick.prompt_show);
        assert!(tick.activity_window_active);

        let tick = manager.update(&ClubUpdateInput {
            delta_time: 0.1,
            window_scale: 0.95,
            xbox_a: true,
            ..Default::default()
        });
        assert_eq!(tick.phase, 3);
        assert!(!tick.performing_activity);

        let tick = manager.update(&ClubUpdateInput {
            delta_time: 0.1,
            window_scale: 0.05,
            ..Default::default()
        });
        assert!(tick.update_reputation);
        assert!(tick.police_fade_out);
        assert!(!tick.police_club_activity);
    }

    #[test]
    fn reminder_shows_three_notifications_at_five() {
        let mut manager = fresh();
        manager.club = ClubType::Art;
        manager.club_activity_reminder = true;

        let tick = manager.update(&ClubUpdateInput {
            hour_time: 17.0,
            ..Default::default()
        });
        assert_eq!(tick.notifications, CLUB_REMINDER_TEXTS.to_vec());
        assert!(!manager.club_activity_reminder);
    }

    #[test]
    fn quitting_a_club_resets_activities_but_counts_a_new_club() {
        let mut manager = fresh();
        manager.quit_club[1] = true;
        manager.activities_attended = 4;

        let quit = manager.update_quit_clubs(true);
        assert_eq!(quit, 1);
        assert_eq!(manager.activities_attended, 1);
        assert!(club_globals::get_quit_club(ClubType::Cooking));
    }

    #[test]
    fn kicked_clubs_are_persisted() {
        let mut manager = fresh();
        manager.clubs_kicked_from[1] = true;
        manager.update_kicked_clubs();
        assert!(club_globals::get_club_kicked(ClubType::Cooking));
    }

    #[test]
    fn club_benefits_match_the_original_branches() {
        let manager = fresh();
        let cooking = manager.activate_club_benefit(ClubType::Cooking, false, false);
        assert!(cooking.feed_list);
        assert!(cooking.refrigerator);

        let occult = manager.deactivate_club_benefit(ClubType::Occult, false, false, false);
        assert_eq!(occult.club_after, Some(ClubType::None));
        assert_eq!(occult.candle_suspicious, Some(true));
        assert!(!occult.occult_robe);

        let gardening = manager.deactivate_club_benefit(ClubType::Gardening, false, false, false);
        assert_eq!(gardening.shed_unlocked, Some(false));
        assert_eq!(gardening.padlock, Some(true));
    }

    #[test]
    fn update_masks_hides_the_button_for_every_mask() {
        let mut manager = fresh();
        manager.masks_len = 4;
        assert_eq!(manager.update_masks(true), vec![true, true, true]);
    }
}
