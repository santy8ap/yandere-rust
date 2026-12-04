//! Engine-independent core of a student's daily routine, ported from
//! `StudentScript.GetDestinations`, its action mapping, `UpdateRoutine` and
//! `ShoeRemovalScript`.
//!
//! Semantics of `Students.json` schedules (easy to get wrong):
//! `ScheduleBlocks[p].time` is the hour at which block `p` **ends**.  A
//! student in phase `p` moves on when `HourTime >= blocks[p].time` (the last
//! block never ends).  Block 0 is always the spawn point; block 1 is usually
//! the locker, where the student changes shoes before the indoor routine.
//!
//! What stays in the engine: resolving a [`Destination`] to a world position
//! (it depends on the school scene), pathfinding and animation.  The engine
//! reports the distance to the current destination and whether the student
//! is busy (event, meeting, dying, ...).

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType, StudentActionType};
use crate::schedule_block::ScheduleBlock;

/// `scheduleBlock.destination` strings handled by `GetDestinations`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Destination {
    #[default]
    Spawn,
    Locker,
    Seat,
    SocialSeat,
    Podium,
    Exit,
    Hangout,
    Week1Hangout,
    Week2Hangout,
    Stairway,
    LunchSpot,
    Slave,
    Club,
    Patrol,
    Clean,
    Practice,
    Follow,
    Guard,
    Sunbathe,
    Graffiti,
    Bully,
    Miyuki,
    Lyrics,
    Nothing,
    /// Any other scene-specific spot, kept verbatim.
    Other(String),
}

impl Destination {
    pub fn parse(name: &str) -> Self {
        match name {
            "Spawn" => Self::Spawn,
            "Locker" => Self::Locker,
            "Seat" => Self::Seat,
            "SocialSeat" => Self::SocialSeat,
            "Podium" => Self::Podium,
            "Exit" => Self::Exit,
            "Hangout" => Self::Hangout,
            "Week1Hangout" => Self::Week1Hangout,
            "Week2Hangout" => Self::Week2Hangout,
            "Stairway" => Self::Stairway,
            "LunchSpot" => Self::LunchSpot,
            "Slave" => Self::Slave,
            "Club" => Self::Club,
            "Patrol" => Self::Patrol,
            "Clean" => Self::Clean,
            "Practice" => Self::Practice,
            "Follow" => Self::Follow,
            "Guard" => Self::Guard,
            "Sunbathe" => Self::Sunbathe,
            "Graffiti" => Self::Graffiti,
            "Bully" => Self::Bully,
            "Miyuki" => Self::Miyuki,
            "Lyrics" => Self::Lyrics,
            "Nothing" => Self::Nothing,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// Student state consulted by the action mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionContext {
    pub persona: PersonaType,
    pub club: ClubType,
    /// Club before any disbanding (`OriginalClub`).
    pub original_club: ClubType,
    /// `StudentManager.MemorialScene.gameObject.activeInHierarchy`: the gym
    /// stage is occupied, so a disbanded Drama Club cannot perform.
    pub memorial_scene_active: bool,
}

impl ActionContext {
    pub fn new(persona: PersonaType, club: ClubType) -> Self {
        Self {
            persona,
            club,
            original_club: club,
            memorial_scene_active: false,
        }
    }
}

/// `scheduleBlock.action` → `StudentActionType`.  `None` for strings the
/// original does not recognise (it then leaves `Actions[ID]` unchanged).
pub fn resolve_action(action: &str, ctx: &ActionContext) -> Option<StudentActionType> {
    use StudentActionType as A;
    Some(match action {
        "Stand" => A::AtLocker,
        "Socialize" => A::Socializing,
        "Game" | "Gaming" => A::Gaming,
        "Slave" => A::Slave,
        "Relax" => A::Relax,
        "Sit" => A::SitAndTakeNotes,
        "Peek" => A::Peek,
        "SocialSit" => {
            if ctx.persona == PersonaType::Sleuth && ctx.club == ClubType::None {
                A::Socializing
            } else {
                A::SitAndSocialize
            }
        }
        "Eat" => A::SitAndEatBento,
        "Shoes" => A::ChangeShoes,
        "Grade" => A::GradePapers,
        "Patrol" => {
            if ctx.original_club != ClubType::None && ctx.club == ClubType::None {
                match ctx.original_club {
                    ClubType::Council => A::SitAndTakeNotes,
                    ClubType::Occult => A::Patrol,
                    _ => A::Socializing, // club disbanded
                }
            } else {
                A::Patrol
            }
        }
        "Search Patrol" => A::SearchPatrol,
        "Gossip" => A::Gossip,
        "Graffiti" => A::Graffiti,
        "Bully" => A::Bully,
        "Read" => A::Read,
        "Text" => A::Texting,
        "Mourn" => A::Mourn,
        "Cuddle" => A::Cuddle,
        "Teach" => A::Teaching,
        "Wait" => A::Wait,
        "Clean" => A::Clean,
        "Shamed" => A::Shamed,
        "Follow" => A::Follow,
        "Sulk" => A::Sulk,
        "Sleuth" => A::Sleuth,
        "Stalk" => A::Stalk,
        "Sketch" => A::Sketch,
        "Sunbathe" => A::Sunbathe,
        "Shock" => A::Shock,
        "Miyuki" => A::Miyuki,
        "Meeting" => A::Meeting,
        "Lyrics" => A::Lyrics,
        "Practice" => A::Practice,
        "Sew" => A::Sew,
        "Paint" => A::Paint,
        "UpdateAppearance" => A::UpdateAppearance,
        "LightCig" => A::LightCig,
        "PlaceBag" => A::PlaceBag,
        "Sleep" => A::Sleep,
        "LightFire" => A::LightFire,
        "Jog" => A::Jog,
        "PrepareFood" => A::PrepareFood,
        "Perform" => A::Perform,
        "PhotoShoot" => A::PhotoShoot,
        "GravurePose" => A::GravurePose,
        "Guard" => A::Guard,
        "Random" => A::Random,
        "HelpTeacher" => A::HelpTeacher,
        "Admire" => A::Admire,
        "Rehearse" => A::Rehearse,
        "Stretch" => A::Stretch,
        "Club" => club_action(ctx),
        "CustomHangout" => A::CustomHangout,
        "CustomPatrol" => A::CustomPatrol,
        "RandomPatrol" => A::RandomPatrol,
        "BakeSale" => A::BakeSale,
        "Picnic" => A::Picnic,
        "DeskDraw" => A::DeskDraw,
        "PrepareFoodForever" => A::PrepareFoodForever,
        "LivingSecurityCamera" => A::LivingSecurityCamera,
        _ => return None,
    })
}

/// The `"Club"` branch.  The original also has an unreachable second
/// `OriginalClub == LightMusic` test; it is dropped here.
fn club_action(ctx: &ActionContext) -> StudentActionType {
    use StudentActionType as A;
    if ctx.club as i32 > ClubType::None as i32 {
        return A::ClubAction;
    }
    match ctx.original_club {
        ClubType::Drama if ctx.memorial_scene_active => A::SitAndTakeNotes,
        ClubType::Drama
        | ClubType::Occult
        | ClubType::Gaming
        | ClubType::MartialArts
        | ClubType::LightMusic
        | ClubType::Sports
        | ClubType::Gardening => A::ClubAction,
        ClubType::Art => A::Sketch,
        _ => A::Socializing, // Cooking, Science, Newspaper, anything else
    }
}

/// Distances at which `UpdateRoutine` considers the student arrived.
pub const SPAWN_ARRIVAL_DISTANCE: f32 = 1.0;
pub const LOCKER_ARRIVAL_DISTANCE: f32 = 0.5;

/// What the engine should do after [`StudentRoutine::update`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoutineEvent {
    None,
    /// Walk to the destination of the new phase.
    NewDestination,
    /// Start the shoe-change animation; call
    /// [`StudentRoutine::finish_changing_shoes`] when it ends.
    StartChangingShoes,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentRoutine {
    blocks: Vec<ScheduleBlock>,
    destinations: Vec<Destination>,
    actions: Vec<StudentActionType>,
    phase: usize,
    indoors: bool,
    changing_shoes: bool,
    leaving: bool,
}

impl StudentRoutine {
    /// `GetDestinations` + action mapping.  Teachers start indoors.
    pub fn new(blocks: Vec<ScheduleBlock>, ctx: &ActionContext, teacher: bool) -> Self {
        let destinations = blocks
            .iter()
            .map(|block| Destination::parse(&block.destination))
            .collect();
        let mut actions = Vec::with_capacity(blocks.len());
        let mut last = StudentActionType::AtLocker; // default(StudentActionType)
        for block in &blocks {
            if let Some(action) = resolve_action(&block.action, ctx) {
                last = action;
            }
            actions.push(last);
        }
        Self {
            blocks,
            destinations,
            actions,
            phase: 0,
            indoors: teacher,
            changing_shoes: false,
            leaving: false,
        }
    }

    pub fn phase(&self) -> usize {
        self.phase
    }

    pub fn blocks(&self) -> &[ScheduleBlock] {
        &self.blocks
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    pub fn destination(&self) -> Option<&Destination> {
        self.destinations.get(self.phase)
    }

    pub fn action(&self) -> Option<StudentActionType> {
        self.actions.get(self.phase).copied()
    }

    /// Get the schedule index for a given weekday (simplified: same schedule every day).
    pub fn get_schedule_index(&self, _weekday: crate::date_and_time::DayOfWeek) -> Option<usize> {
        if self.blocks.is_empty() {
            None
        } else {
            Some(self.phase.min(self.blocks.len() - 1))
        }
    }

    pub fn indoors(&self) -> bool {
        self.indoors
    }

    pub fn changing_shoes(&self) -> bool {
        self.changing_shoes
    }

    pub fn leaving(&self) -> bool {
        self.leaving
    }

    /// One `UpdateRoutine` step.  `busy` covers `InEvent`, `Meeting`,
    /// `Dying`, `Posing`, sleeping, club activity lock, ...
    pub fn update(&mut self, hour_time: f32, distance_to_destination: f32, busy: bool) -> RoutineEvent {
        if self.blocks.is_empty() || self.changing_shoes {
            return RoutineEvent::None;
        }
        // "For some reason, Phase was greater than their number of ScheduleBlocks."
        self.phase = self.phase.min(self.blocks.len() - 1);

        if !self.indoors {
            if self.phase == 0 {
                if distance_to_destination < SPAWN_ARRIVAL_DISTANCE && self.blocks.len() > 1 {
                    self.phase = 1;
                    self.destinations[1] = Destination::Locker;
                    return RoutineEvent::NewDestination;
                }
            } else if distance_to_destination < LOCKER_ARRIVAL_DISTANCE && !busy {
                self.changing_shoes = true;
                return RoutineEvent::StartChangingShoes;
            }
            return RoutineEvent::None;
        }

        if self.phase + 1 < self.blocks.len() && hour_time >= self.blocks[self.phase].time && !busy {
            self.phase += 1;
            return RoutineEvent::NewDestination;
        }

        // Change back into outdoor shoes at the locker before leaving.
        if self.action() == Some(StudentActionType::ChangeShoes)
            && distance_to_destination < LOCKER_ARRIVAL_DISTANCE
            && !busy
            && !self.leaving
        {
            self.changing_shoes = true;
            return RoutineEvent::StartChangingShoes;
        }
        RoutineEvent::None
    }

    /// End of `ShoeRemovalScript`: arriving students go indoors; students
    /// changing back leave school (next phase, or the exit).
    pub fn finish_changing_shoes(&mut self) -> RoutineEvent {
        if !self.changing_shoes {
            return RoutineEvent::None;
        }
        self.changing_shoes = false;
        if !self.indoors {
            self.indoors = true;
            return RoutineEvent::None;
        }
        self.leaving = true;
        if self.phase + 1 < self.blocks.len() {
            self.phase += 1;
        } else {
            self.destinations[self.phase] = Destination::Exit;
        }
        RoutineEvent::NewDestination
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taro() -> StudentRoutine {
        // Real schedule of student 1 (Taro Yamada).
        let times = [7.0, 7.0, 8.0, 13.01, 13.375, 15.51, 16.0, 17.25, 99.0, 99.0];
        let dest = "Spawn_Locker_Hangout_Seat_LunchSpot_Seat_Clean_Hangout_Locker_Exit";
        let act = "Stand_Stand_Read_Sit_Eat_Sit_Clean_Read_Shoes_Stand";
        let blocks = times
            .iter()
            .zip(dest.split('_'))
            .zip(act.split('_'))
            .map(|((t, d), a)| ScheduleBlock::new(*t, d, a))
            .collect();
        StudentRoutine::new(blocks, &ActionContext::new(PersonaType::Loner, ClubType::None), false)
    }

    #[test]
    fn arrival_shoes_then_schedule() {
        let mut r = taro();
        assert_eq!(r.destination(), Some(&Destination::Spawn));
        assert_eq!(r.update(7.0, 5.0, false), RoutineEvent::None);
        assert_eq!(r.update(7.0, 0.5, false), RoutineEvent::NewDestination);
        assert_eq!(r.destination(), Some(&Destination::Locker));
        assert_eq!(r.update(7.1, 0.2, false), RoutineEvent::StartChangingShoes);
        assert_eq!(r.update(7.1, 0.2, false), RoutineEvent::None);
        r.finish_changing_shoes();
        assert!(r.indoors());
        // Block 1 ended at 7:00, so the student heads to the hangout.
        assert_eq!(r.update(7.2, 0.0, false), RoutineEvent::NewDestination);
        assert_eq!(r.destination(), Some(&Destination::Hangout));
        assert_eq!(r.action(), Some(StudentActionType::Read));
        // Block 2 ends at 8:00.
        assert_eq!(r.update(7.99, 0.0, false), RoutineEvent::None);
        assert_eq!(r.update(8.0, 0.0, true), RoutineEvent::None); // busy
        assert_eq!(r.update(8.0, 0.0, false), RoutineEvent::NewDestination);
        assert_eq!(r.destination(), Some(&Destination::Seat));
        assert_eq!(r.action(), Some(StudentActionType::SitAndTakeNotes));
    }

    #[test]
    fn end_of_day_changes_shoes_and_leaves() {
        let mut r = taro();
        r.update(7.0, 0.0, false);
        r.update(7.0, 0.0, false);
        r.finish_changing_shoes();
        for _ in 0..10 {
            r.update(17.3, 10.0, false);
        }
        assert_eq!(r.destination(), Some(&Destination::Locker));
        assert_eq!(r.action(), Some(StudentActionType::ChangeShoes));
        assert_eq!(r.update(17.3, 0.1, false), RoutineEvent::StartChangingShoes);
        assert_eq!(r.finish_changing_shoes(), RoutineEvent::NewDestination);
        assert!(r.leaving());
        assert_eq!(r.destination(), Some(&Destination::Exit));
        // The last block (time 99) never ends.
        assert_eq!(r.update(23.0, 0.0, false), RoutineEvent::None);
    }

    #[test]
    fn teachers_skip_the_entrance() {
        let blocks = vec![
            ScheduleBlock::new(7.0, "Spawn", "Stand"),
            ScheduleBlock::new(8.25, "Seat", "Grade"),
            ScheduleBlock::new(13.0, "Podium", "Teach"),
        ];
        let ctx = ActionContext::new(PersonaType::Strict, ClubType::Teacher);
        let mut r = StudentRoutine::new(blocks, &ctx, true);
        assert_eq!(r.update(7.5, 50.0, false), RoutineEvent::NewDestination);
        assert_eq!(r.action(), Some(StudentActionType::GradePapers));
    }

    #[test]
    fn action_mapping_branches() {
        let mut ctx = ActionContext::new(PersonaType::Sleuth, ClubType::None);
        assert_eq!(resolve_action("SocialSit", &ctx), Some(StudentActionType::Socializing));
        ctx.original_club = ClubType::Council;
        assert_eq!(resolve_action("Patrol", &ctx), Some(StudentActionType::SitAndTakeNotes));
        ctx.original_club = ClubType::Art;
        assert_eq!(resolve_action("Club", &ctx), Some(StudentActionType::Sketch));
        ctx.original_club = ClubType::Drama;
        ctx.memorial_scene_active = true;
        assert_eq!(resolve_action("Club", &ctx), Some(StudentActionType::SitAndTakeNotes));
        assert_eq!(resolve_action("Search Patrol", &ctx), Some(StudentActionType::SearchPatrol));
        assert_eq!(resolve_action("Nothing", &ctx), None);
    }

    #[test]
    fn every_action_in_students_json_is_known() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/JSON/Students.json");
        let students = crate::student_json::StudentJson::load_from_json(path).unwrap();
        let ctx = ActionContext::new(PersonaType::None, ClubType::Art);
        for student in &students {
            for block in student.schedule_blocks() {
                let known = resolve_action(&block.action, &ctx).is_some();
                // These appear in the data but have no action branch.
                let unmapped = matches!(block.action.as_str(), "Nothing" | "Spawn" | "Locker" | "Exit");
                assert!(known || unmapped, "unknown action {:?}", block.action);
            }
        }
    }
}
