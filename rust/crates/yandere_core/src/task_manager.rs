//! Engine-independent port of `TaskManagerScript.cs`.
//!
//! The original manager owns the 100 student side-quests: it reads their
//! persisted status from `TaskGlobals`, decides when a student's `TaskPhase`
//! becomes "ready to turn in", spawns or destroys the task props and checks
//! the requirements that unlock a task.  Unity scene objects, prompts,
//! notifications and schedule mutations are exposed through [`TaskTick`], and
//! the `StudentManager`/`Yandere` state is read from a [`TaskWorld`] snapshot.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::enums::ClubType;
use crate::globals::{game_globals, player_globals, task_globals};
use crate::math::Vector3;
use crate::schedule_block::ScheduleBlock;

/// `TaskStatus` is indexed `1..100`; index 0 is unused.
pub const TASK_ARRAY_LEN: usize = 101;

/// `GirlsQuestioned` is indexed `1..5`; index 0 is unused.
pub const GIRLS_QUESTIONED_LEN: usize = 6;

/// `PhotoGallery` arrays are indexed `1..25`; index 0 is unused.
pub const PHOTO_ARRAY_LEN: usize = 26;

/// The `StudentScript` fields that `TaskManagerScript` reads or writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskStudent {
    /// `StudentManager.Students[id] != null`.
    pub present: bool,
    pub task_phase: i32,
    pub friend: bool,
    pub position: Vector3,
    /// `StudentScript.ScheduleBlocks`.
    pub schedule_blocks: Vec<ScheduleBlock>,
}

impl Default for TaskStudent {
    fn default() -> Self {
        Self {
            present: true,
            task_phase: 0,
            friend: false,
            position: Vector3::ZERO,
            schedule_blocks: Vec::new(),
        }
    }
}

/// `PromptScript.Circle[3]`, used by `CheckTaskPickups`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskPrompt {
    pub circle3_present: bool,
    pub circle3_fill: f32,
    pub enabled: bool,
}

impl Default for TaskPrompt {
    fn default() -> Self {
        Self {
            circle3_present: true,
            circle3_fill: 0.0,
            enabled: true,
        }
    }
}

/// `Yandere.Inventory` values used by the task checks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskInventory {
    /// `Inventory.ItemsCollected`, keyed by item ID.
    pub items_collected: BTreeMap<i32, i32>,
    /// `Inventory.ItemsRequested`, keyed by generic item ID.
    pub items_requested: BTreeMap<i32, i32>,
    pub brought_carrots_to_school: bool,
    pub american_flag: bool,
    pub pink_cloth: bool,
    pub pink_socks: bool,
    pub money: f32,
    pub flyers: i32,
    pub books: i32,
    pub id_card: bool,
}

/// `Yandere.PauseScreen.PhotoGallery`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskPhotoGallery {
    pub kitten: [bool; PHOTO_ARRAY_LEN],
    pub guitar: [bool; PHOTO_ARRAY_LEN],
    pub horuda: [bool; PHOTO_ARRAY_LEN],
}

impl Default for TaskPhotoGallery {
    fn default() -> Self {
        Self {
            kitten: [false; PHOTO_ARRAY_LEN],
            guitar: [false; PHOTO_ARRAY_LEN],
            horuda: [false; PHOTO_ARRAY_LEN],
        }
    }
}

/// `Yandere.Class` grades used by `CheckTaskRequirement`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskGrades {
    pub biology: i32,
    pub chemistry: i32,
    pub language: i32,
    pub physical: i32,
    pub psychology: i32,
}

/// `PickUpScript CarBattery` state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskCarBattery {
    pub broken: bool,
    pub position: Vector3,
}

impl Default for TaskCarBattery {
    fn default() -> Self {
        Self {
            broken: false,
            position: Vector3::ZERO,
        }
    }
}

/// The scene/student state that `TaskManagerScript` inspects.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskWorld {
    /// `StudentManager.Eighties`.
    pub eighties: bool,
    pub students: BTreeMap<usize, TaskStudent>,
    pub prompts: BTreeMap<usize, TaskPrompt>,
    /// IDs whose `TaskObjects[id]` is not null.
    pub task_objects: BTreeSet<usize>,
    /// `ModernTaskPrompt.Removed`.
    pub modern_task_prompt_removed: bool,
    pub amai_plate_active: bool,
    pub amai_plate_food: i32,
    pub inventory: TaskInventory,
    pub photos: TaskPhotoGallery,
    /// `SocialMedia.BlogKnown`, indexed `1..4`.
    pub blog_known: [bool; 5],
    /// `GameGlobals.ExperiencedDream`.
    pub experienced_dream: bool,
    /// `Yandere.Friends`.
    pub friends: i32,
    /// `PlayerGlobals.Friends`.
    pub player_globals_friends: i32,
    /// `Yandere.Police.EndOfDay.NewFriends`.
    pub police_new_friends: i32,
    /// `Yandere.Club`.
    pub club: ClubType,
    /// `DateGlobals.Week`.
    pub week: i32,
    /// `Yandere.Class` grades.
    pub grades: TaskGrades,
    /// `Clock.HourTime`.
    pub clock_hour: f32,
    /// `WeaponManager.Weapons[1].transform.position`.
    pub weapon_1: Option<Vector3>,
    /// `PickUpScript CarBattery`; `None` models a null reference.
    pub car_battery: Option<TaskCarBattery>,
    /// `Yandere.Bookbag.ConcealedPickup == CarBattery`.
    pub bookbag_concealed_car_battery: bool,
    /// `Yandere.Bookbag.transform.position`.
    pub bookbag_position: Vector3,
    /// `CombatMinigame.PracticeWindow.DefeatedSho`.
    pub defeated_sho: bool,
    /// `Yandere.WeaponManager.DumbbellNear`.
    pub dumbbell_near: bool,
    /// `MuddyFootprintParent.childCount`.
    pub muddy_footprint_child_count: usize,
    /// `FixedDummy.activeInHierarchy`.
    pub fixed_dummy_active: bool,
    /// `GravureShoot.Complete`.
    pub gravure_complete: bool,
    /// `TapePlayer.MelodyRecording`.
    pub tape_melody_recording: bool,
    /// `Kitten.Caught`.
    pub kitten_caught: bool,
    /// `Kitten.transform.position`.
    pub kitten_position: Vector3,
    /// `Flyers.activeInHierarchy` (the child, not its parent).
    pub flyers_active: bool,
    /// `Books.activeInHierarchy` (the child, not its parent).
    pub books_active: bool,
    /// `StudentManager.OpinionsLearned.StudentOpinions[student].Opinions[topic]`.
    pub opinions_learned: [[bool; PHOTO_ARRAY_LEN]; 11],
    /// `Yandere.EightiesBikiniAttacher.newRenderer != null && enabled`.
    pub bikini_renderer: bool,
    /// `StudentManager.GenericTaskIDs`, keyed by student ID.
    pub generic_task_ids: BTreeMap<usize, i32>,
    /// `ClubGlobals.GetClubClosed(ClubType.LightMusic)`.
    pub light_music_closed: bool,
}

impl Default for TaskWorld {
    fn default() -> Self {
        Self {
            eighties: false,
            students: BTreeMap::new(),
            prompts: BTreeMap::new(),
            task_objects: BTreeSet::new(),
            modern_task_prompt_removed: false,
            amai_plate_active: true,
            amai_plate_food: 0,
            inventory: TaskInventory::default(),
            photos: TaskPhotoGallery::default(),
            blog_known: [false; 5],
            experienced_dream: false,
            friends: 0,
            player_globals_friends: 0,
            police_new_friends: 0,
            club: ClubType::None,
            week: 1,
            grades: TaskGrades::default(),
            clock_hour: 8.0,
            weapon_1: None,
            car_battery: None,
            bookbag_concealed_car_battery: false,
            bookbag_position: Vector3::ZERO,
            defeated_sho: false,
            dumbbell_near: false,
            muddy_footprint_child_count: 0,
            fixed_dummy_active: false,
            gravure_complete: false,
            tape_melody_recording: false,
            kitten_caught: false,
            kitten_position: Vector3::ZERO,
            flyers_active: false,
            books_active: false,
            opinions_learned: [[false; PHOTO_ARRAY_LEN]; 11],
            bikini_renderer: false,
            generic_task_ids: BTreeMap::new(),
            light_music_closed: false,
        }
    }
}

/// Presentation changes produced by `Start`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskStartTick {
    pub hidden_task_objects: Vec<usize>,
    pub eighties: bool,
    pub custom: bool,
}

/// Presentation changes produced by `GetTaskStatus`, `CheckTaskPickups`,
/// `UpdateTaskStatus` and `SaveTaskStatuses`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskTick {
    /// New `StudentScript.TaskPhase` values, keyed by student ID.
    pub task_phases: BTreeMap<usize, i32>,
    /// New `TaskObjects[id].SetActive` values.
    pub task_object_active: BTreeMap<usize, bool>,
    /// New `PromptScript.enabled` values.
    pub prompts_enabled: BTreeMap<usize, bool>,
    pub destroyed_task_objects: Vec<usize>,
    /// Changes to the manager's own `TaskStatus` array.
    pub status_changes: BTreeMap<usize, i32>,
    /// `Yandere.Inventory.ItemsRequested[id] += 1`.
    pub generic_item_requests: Vec<i32>,
    pub hide_muddy_footprints: bool,
    /// `ModernTaskPrompt.ChangeFlag()`.
    pub modern_prompt_flag_changed: bool,
    /// `StudentManager.SetTopicLearnedByStudent(topic, student, value)`.
    pub learned_topics: Vec<(i32, i32, bool)>,
    /// `NotificationManager` opinion topics (e.g. "Cats").
    pub opinion_topics: Vec<&'static str>,
    /// `ClothScript.PinkSockTask = true`.
    pub pink_sock_task: bool,
    pub activate_flyers_parent: bool,
    pub activate_books_parent: bool,
    pub activate_kitten: bool,
    pub activate_gravure_shoot: bool,
    /// `TapePlayer.Prompt.enabled`.
    pub tape_player_prompt_enabled: Option<bool>,
    /// Students whose schedule blocks 6 and 7 become "Wait".
    pub schedule_blocks_to_wait: Vec<usize>,
    /// `StudentScript.GetDestinations()` call.
    pub recompute_destinations: Vec<usize>,
    /// `PlayerGlobals.SetStudentFriend(id, value)` calls.
    pub saved_friend_status: Vec<(usize, bool)>,
}

impl TaskTick {
    fn merge(&mut self, other: TaskTick) {
        self.task_phases.extend(other.task_phases);
        self.task_object_active.extend(other.task_object_active);
        self.prompts_enabled.extend(other.prompts_enabled);
        self.destroyed_task_objects
            .extend(other.destroyed_task_objects);
        self.status_changes.extend(other.status_changes);
        self.generic_item_requests
            .extend(other.generic_item_requests);
        self.hide_muddy_footprints |= other.hide_muddy_footprints;
        self.modern_prompt_flag_changed |= other.modern_prompt_flag_changed;
        self.learned_topics.extend(other.learned_topics);
        self.opinion_topics.extend(other.opinion_topics);
        self.pink_sock_task |= other.pink_sock_task;
        self.activate_flyers_parent |= other.activate_flyers_parent;
        self.activate_books_parent |= other.activate_books_parent;
        self.activate_kitten |= other.activate_kitten;
        self.activate_gravure_shoot |= other.activate_gravure_shoot;
        if other.tape_player_prompt_enabled.is_some() {
            self.tape_player_prompt_enabled = other.tape_player_prompt_enabled;
        }
        self.schedule_blocks_to_wait
            .extend(other.schedule_blocks_to_wait);
        self.recompute_destinations
            .extend(other.recompute_destinations);
        self.saved_friend_status.extend(other.saved_friend_status);
    }
}

/// Result of `CheckTaskRequirement`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRequirement {
    pub impossible: bool,
    pub proceed: bool,
}

/// Port of `TaskManagerScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskManager {
    /// `TaskStatus`, indexed like the original (index 0 unused).
    pub task_status: Vec<i32>,
    /// `GirlsQuestioned`, indexed like the original (index 0 unused).
    pub girls_questioned: Vec<bool>,
    pub initialized: bool,
    pub eighties: bool,
    pub mentored: bool,
    pub custom: bool,
    pub impossible: bool,
    pub proceed: bool,
}

impl Default for TaskManager {
    fn default() -> Self {
        Self {
            task_status: vec![0; TASK_ARRAY_LEN],
            girls_questioned: vec![false; GIRLS_QUESTIONED_LEN],
            initialized: false,
            eighties: false,
            mentored: false,
            custom: false,
            impossible: false,
            proceed: false,
        }
    }
}

fn student(world: &TaskWorld, id: usize) -> Option<&TaskStudent> {
    world.students.get(&id).filter(|student| student.present)
}

fn set_phase(world: &TaskWorld, tick: &mut TaskTick, id: usize, phase: i32) {
    if student(world, id).is_some() {
        tick.task_phases.insert(id, phase);
    }
}

fn set_object(world: &TaskWorld, tick: &mut TaskTick, id: usize, active: bool) {
    if world.task_objects.contains(&id) {
        tick.task_object_active.insert(id, active);
    }
}

fn prompt_ready(world: &TaskWorld, id: usize) -> bool {
    world
        .prompts
        .get(&id)
        .is_some_and(|prompt| prompt.circle3_present && prompt.circle3_fill == 0.0)
}

impl TaskManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskManagerScript.Start`.
    pub fn start(&mut self, task_objects: &BTreeSet<usize>) -> TaskStartTick {
        self.eighties = game_globals::eighties();
        self.custom = game_globals::custom_mode();

        let mut tick = TaskStartTick {
            eighties: self.eighties,
            custom: self.custom,
            ..Default::default()
        };
        if game_globals::eighties_tutorial() {
            tick.hidden_task_objects = task_objects.iter().copied().filter(|id| *id > 0).collect();
        }
        tick
    }

    /// `TaskManagerScript.GetTaskStatus`.
    pub fn get_task_status(&mut self, world: &TaskWorld) -> TaskTick {
        let mut tick = TaskTick::default();
        if self.initialized {
            return tick;
        }

        for i in 1..TASK_ARRAY_LEN {
            self.task_status[i] = task_globals::get_task_status(i as i32);
        }

        for &id in &world.task_objects {
            tick.task_object_active.insert(id, false);
        }

        let update = self.update_task_status(world);
        tick.merge(update);

        if self.eighties {
            tick.hide_muddy_footprints = true;
            for i in 1..TASK_ARRAY_LEN {
                if self.task_status[i] != 1 {
                    continue;
                }
                if student(world, i).is_some() {
                    if let Some(&generic_id) = world.generic_task_ids.get(&i) {
                        if generic_id > 0 {
                            tick.generic_item_requests.push(generic_id);
                        }
                    }
                }
            }
        } else if self.task_status[46] == 1 {
            task_globals::set_task_status(46, 0);
            self.task_status[46] = 0;
            tick.status_changes.insert(46, 0);
        }

        self.initialized = true;
        tick
    }

    /// `TaskManagerScript.CheckTaskPickups`.
    pub fn check_task_pickups(&mut self, world: &TaskWorld) -> TaskTick {
        let mut tick = TaskTick::default();
        if world.eighties {
            return tick;
        }

        for id in [4, 11, 25, 37, 41] {
            if self.task_status[id] != 1 || !prompt_ready(world, id) {
                continue;
            }

            set_phase(world, &mut tick, id, 5);
            self.task_status[id] = 2;
            tick.status_changes.insert(id, 2);
            tick.destroyed_task_objects.push(id);

            if id == 11 {
                tick.opinion_topics.push("Cats");
                tick.learned_topics.push((15, 11, true));
            }
        }

        tick
    }

    /// `TaskManagerScript.UpdateTaskStatus`.
    pub fn update_task_status(&mut self, world: &TaskWorld) -> TaskTick {
        let mut tick = TaskTick::default();

        if !world.eighties {
            if world.modern_task_prompt_removed {
                tick.modern_prompt_flag_changed = true;
            }

            if self.task_status[4] == 1 {
                if student(world, 4).is_some() {
                    if student(world, 4).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(4, 4);
                    }
                    set_object(world, &mut tick, 4, true);
                }
            } else {
                set_object(world, &mut tick, 4, false);
            }

            if self.task_status[8] == 1 {
                if let Some(student) = student(world, 8) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(8, 4);
                    }
                    if world
                        .inventory
                        .items_collected
                        .get(&5)
                        .is_some_and(|count| *count > 0)
                    {
                        tick.task_phases.insert(8, 5);
                    }
                }
            }

            if self.task_status[11] == 1 {
                if student(world, 11).is_some() {
                    if student(world, 11).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(11, 4);
                    }
                    set_object(world, &mut tick, 11, true);
                }
            } else {
                set_object(world, &mut tick, 11, false);
            }

            if self.task_status[12] == 1 {
                if student(world, 12).is_some() {
                    if student(world, 12).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(12, 4);
                    }
                    if !world.amai_plate_active {
                        set_object(world, &mut tick, 12, true);
                    }
                }
                if world.amai_plate_food == 0 {
                    set_phase(world, &mut tick, 12, 5);
                }
            } else {
                set_object(world, &mut tick, 12, false);
            }

            if self.task_status[21] == 1
                && world.blog_known[1]
                && world.blog_known[2]
                && world.blog_known[3]
                && world.blog_known[4]
            {
                set_phase(world, &mut tick, 21, 5);
            }

            if self.task_status[22] == 1 && world.inventory.brought_carrots_to_school {
                set_phase(world, &mut tick, 22, 5);
            }

            if self.task_status[23] == 1 {
                if world.inventory.american_flag {
                    set_phase(world, &mut tick, 23, 5);
                    tick.prompts_enabled.insert(23, false);
                } else {
                    tick.prompts_enabled.insert(23, true);
                }
            }

            if self.task_status[24] == 1 && world.experienced_dream {
                set_phase(world, &mut tick, 24, 5);
            }

            if self.task_status[25] == 1 {
                if student(world, 25).is_some() {
                    if student(world, 25).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(25, 4);
                    }
                    set_object(world, &mut tick, 25, true);
                }
            } else {
                set_object(world, &mut tick, 25, false);
            }

            if self.task_status[28] == 1 {
                if let Some(student) = student(world, 28) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(28, 4);
                    }
                    for i in 1..26 {
                        if world.photos.kitten[i] {
                            tick.task_phases.insert(28, 5);
                        }
                    }
                }
            }

            if self.task_status[30] == 1 && student(world, 30).is_some_and(|s| s.task_phase == 0) {
                tick.task_phases.insert(30, 4);
            }

            if self.task_status[36] == 1 {
                if let Some(student) = student(world, 36) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(36, 4);
                    }
                    if self.girls_questioned[1]
                        && self.girls_questioned[2]
                        && self.girls_questioned[3]
                        && self.girls_questioned[4]
                        && self.girls_questioned[5]
                    {
                        tick.task_phases.insert(36, 5);
                    }
                }
            }

            if self.task_status[37] == 1 {
                if student(world, 37).is_some() {
                    if student(world, 37).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(37, 4);
                    }
                    set_object(world, &mut tick, 37, true);
                }
            } else {
                set_object(world, &mut tick, 37, false);
            }

            if self.task_status[38] == 1 {
                if student(world, 38).is_some_and(|s| s.task_phase == 0) {
                    tick.task_phases.insert(38, 4);
                }
            } else if self.task_status[38] == 2 {
                set_phase(world, &mut tick, 38, 5);
            }

            if self.task_status[41] == 1 {
                if student(world, 41).is_some() {
                    if student(world, 41).is_some_and(|s| s.task_phase == 0) {
                        tick.task_phases.insert(41, 4);
                    }
                    set_object(world, &mut tick, 41, true);
                }
            } else {
                set_object(world, &mut tick, 41, false);
            }

            if self.task_status[46] == 1 {
                if let (Some(budo), Some(osana)) = (student(world, 46), student(world, 10)) {
                    if Vector3::distance(budo.position, osana.position) < 2.0 {
                        tick.task_phases.insert(46, 5);
                    }
                }
            }

            if self.task_status[47] == 1 {
                if let Some(student) = student(world, 47) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(47, 4);
                    }
                    if world.defeated_sho {
                        tick.task_phases.insert(47, 5);
                    }
                }
            }

            if self.task_status[48] == 1 {
                if let Some(student) = student(world, 48) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(48, 4);
                    }
                    if world.dumbbell_near {
                        tick.task_phases.insert(48, 5);
                    }
                }
            }

            if self.task_status[49] == 1 {
                if let Some(student) = student(world, 49) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(49, 4);
                    }
                    if world.muddy_footprint_child_count == 0 {
                        tick.task_phases.insert(49, 5);
                    }
                }
            }

            if self.task_status[50] == 1 {
                if let Some(student) = student(world, 50) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(50, 4);
                    }
                    if world.fixed_dummy_active {
                        tick.task_phases.insert(50, 5);
                    }
                }
            }

            if world.light_music_closed || student(world, 51).is_none() {
                set_phase(world, &mut tick, 52, 100);
                self.task_status[52] = 100;
                tick.status_changes.insert(52, 100);
            } else if self.task_status[52] == 1 && student(world, 52).is_some() {
                tick.task_phases.insert(52, 4);
                for i in 1..26 {
                    if world.photos.guitar[i] {
                        tick.task_phases.insert(52, 5);
                    }
                }
            }

            if self.task_status[65] == 1 {
                if let Some(student) = student(world, 65) {
                    if student.task_phase == 0 {
                        tick.task_phases.insert(65, 4);
                    }
                    let near_battery = world.car_battery.is_some_and(|battery| {
                        !battery.broken
                            && Vector3::distance(student.position, battery.position) < 2.0
                    });
                    let near_bookbag = world.car_battery.is_some_and(|battery| {
                        !battery.broken
                            && world.bookbag_concealed_car_battery
                            && Vector3::distance(student.position, world.bookbag_position) < 2.0
                    });
                    if near_battery || near_bookbag {
                        tick.task_phases.insert(65, 5);
                    } else {
                        tick.task_phases.insert(65, 4);
                    }
                }
            }

            if self.task_status[81] != 1 || student(world, 81).is_none() {
                return tick;
            }
            if student(world, 81).is_some_and(|s| s.task_phase == 0) {
                tick.task_phases.insert(81, 4);
            }
            for i in 1..26 {
                if world.photos.horuda[i] {
                    tick.task_phases.insert(81, 5);
                }
            }
        } else {
            if self.custom {
                return tick;
            }

            if self.task_status[11] == 1 && student(world, 11).is_some() {
                if !world.inventory.pink_cloth {
                    tick.pink_sock_task = true;
                }
                if world.inventory.pink_socks {
                    tick.task_phases.insert(11, 5);
                }
            }

            if self.task_status[12] == 1 && student(world, 12).is_some() {
                let mut learned = 0;
                for student_id in 6..11 {
                    for topic in 1..26 {
                        if world.opinions_learned[student_id][topic] {
                            learned += 1;
                        }
                    }
                }
                if learned > 9 {
                    tick.task_phases.insert(12, 5);
                }
            }

            if self.task_status[13] == 1 && student(world, 13).is_some() {
                tick.activate_flyers_parent = true;
                if world.flyers_active && world.inventory.flyers == 0 {
                    tick.task_phases.insert(13, 5);
                }
            }

            if self.task_status[14] == 1 {
                if let Some(student) = student(world, 14) {
                    tick.activate_kitten = true;
                    if world.kitten_caught
                        && Vector3::distance(student.position, world.kitten_position) < 5.0
                    {
                        tick.task_phases.insert(14, 5);
                    }
                }
            }

            if self.task_status[15] == 1 {
                if student(world, 15).is_some() {
                    if world.inventory.money > 999.99 {
                        tick.task_phases.insert(15, 5);
                    } else {
                        tick.task_phases.insert(15, 4);
                    }
                }
            }

            if self.task_status[16] == 1 && student(world, 16).is_some() {
                tick.tape_player_prompt_enabled = Some(true);
                if world.tape_melody_recording {
                    tick.task_phases.insert(16, 5);
                }
            }

            if self.task_status[17] == 1 && student(world, 17).is_some() {
                tick.activate_books_parent = true;
                if world.books_active && world.inventory.books == 0 {
                    tick.task_phases.insert(17, 5);
                }
            }

            if self.task_status[18] == 1 && student(world, 18).is_some() && world.friends > 19 {
                tick.task_phases.insert(18, 5);
            }

            if self.task_status[19] == 1 && student(world, 19).is_some() {
                tick.activate_gravure_shoot = true;
                if world.gravure_complete {
                    tick.task_phases.insert(19, 5);
                }
            }

            if self.task_status[20] == 1 && student(world, 20).is_some() && world.clock_hour < 8.0 {
                if let (Some(weapon), Some(student)) = (world.weapon_1, student(world, 20)) {
                    if Vector3::distance(student.position, weapon) < 3.0 {
                        tick.task_phases.insert(20, 5);
                    }
                }
            }

            if self.task_status[79] == 1 && student(world, 79).is_some() {
                if student(world, 79).is_some_and(|s| s.schedule_blocks.len() >= 8) {
                    tick.schedule_blocks_to_wait.push(79);
                }
                tick.recompute_destinations.push(79);
            }
        }

        tick
    }

    /// `TaskManagerScript.CheckTaskRequirement`.
    pub fn check_task_requirement(
        &mut self,
        student_id: usize,
        world: &TaskWorld,
    ) -> TaskRequirement {
        self.impossible = false;
        self.proceed = false;

        if !self.eighties {
            match student_id {
                21 => {
                    if world.week == 2 {
                        self.proceed = true;
                    }
                }
                46 => {
                    let all_friends = [47, 48, 49, 50]
                        .into_iter()
                        .all(|id| student(world, id).is_some_and(|s| s.friend));
                    self.proceed = all_friends;
                }
                _ => {}
            }
        } else {
            match student_id {
                12 => {
                    self.proceed = (6..=10).any(|id| student(world, id).is_some_and(|s| s.friend));
                    self.impossible = (6..=10).all(|id| student(world, id).is_none());
                }
                13 => {
                    if world.grades.language > 0 {
                        self.proceed = true;
                    }
                }
                14 => {
                    if world.grades.physical > 0 {
                        self.proceed = true;
                    }
                }
                15 => {
                    if world.inventory.money > 499.99 {
                        self.proceed = true;
                    }
                }
                16 => {
                    if world.club == ClubType::LightMusic {
                        self.proceed = true;
                    }
                    if world.light_music_closed {
                        self.impossible = true;
                    }
                }
                17 => {
                    let grades = world.grades;
                    if grades.biology == 5
                        || grades.chemistry == 5
                        || grades.language == 5
                        || grades.physical == 5
                        || grades.psychology == 5
                    {
                        self.proceed = true;
                    }
                }
                18 => {
                    if world.friends > 9
                        || world.player_globals_friends + world.police_new_friends > 9
                    {
                        self.proceed = true;
                    }
                }
                19 => {
                    if world.bikini_renderer {
                        self.proceed = true;
                    }
                }
                20 => {
                    if world.inventory.id_card {
                        self.proceed = true;
                    }
                }
                _ => {}
            }
        }

        TaskRequirement {
            impossible: self.impossible,
            proceed: self.proceed,
        }
    }

    /// `TaskManagerScript.SaveTaskStatuses`.
    pub fn save_task_statuses(&self, world: &TaskWorld) -> TaskTick {
        let mut tick = TaskTick::default();
        for i in 1..TASK_ARRAY_LEN {
            task_globals::set_task_status(i as i32, self.task_status[i]);
            if let Some(student) = student(world, i) {
                player_globals::set_student_friend(i as i32, student.friend);
                tick.saved_friend_status.push((i, student.friend));
            }
        }
        tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    fn fresh() -> TaskManager {
        prefs::reset();
        game_globals::set_profile(1);
        game_globals::set_eighties(false);
        game_globals::set_custom_mode(false);
        game_globals::set_eighties_tutorial(false);
        TaskManager::new()
    }

    #[test]
    fn start_reads_globals_and_hides_tutorial_objects() {
        let mut manager = fresh();
        game_globals::set_eighties(true);
        game_globals::set_custom_mode(true);
        game_globals::set_eighties_tutorial(true);

        let objects = BTreeSet::from([1, 2, 5]);
        let tick = manager.start(&objects);

        assert_eq!(tick.hidden_task_objects, vec![1, 2, 5]);
        assert!(tick.eighties);
        assert!(tick.custom);
        assert!(manager.eighties);
        assert!(manager.custom);

        game_globals::set_eighties_tutorial(false);
        let tick = manager.start(&objects);
        assert!(tick.hidden_task_objects.is_empty());
    }

    #[test]
    fn get_task_status_loads_globals_and_resets_modern_task_46() {
        let mut manager = fresh();
        task_globals::set_task_status(4, 1);
        task_globals::set_task_status(46, 1);

        let mut world = TaskWorld::default();
        world.task_objects.extend([4, 46]);
        world.students.insert(4, TaskStudent::default());

        let tick = manager.get_task_status(&world);

        assert_eq!(manager.task_status[4], 1);
        assert_eq!(manager.task_status[46], 0);
        assert_eq!(task_globals::get_task_status(46), 0);
        assert_eq!(tick.task_object_active.get(&4), Some(&true));
        assert_eq!(tick.task_object_active.get(&46), Some(&false));
        assert_eq!(tick.status_changes.get(&46), Some(&0));
        assert!(manager.initialized);

        task_globals::set_task_status(4, 2);
        let second = manager.get_task_status(&world);
        assert!(second.task_object_active.is_empty());
        assert_eq!(manager.task_status[4], 1);
    }

    #[test]
    fn get_task_status_eighties_requests_generic_items_and_hides_footprints() {
        let mut manager = fresh();
        game_globals::set_eighties(true);
        manager.start(&BTreeSet::new());
        task_globals::set_task_status(4, 1);
        task_globals::set_task_status(8, 1);
        task_globals::set_task_status(9, 1);

        let mut world = TaskWorld::default();
        world.eighties = true;
        world.students.insert(4, TaskStudent::default());
        world.students.insert(8, TaskStudent::default());
        world.generic_task_ids.insert(4, 12);
        world.generic_task_ids.insert(8, 0);
        world.generic_task_ids.insert(9, 77);

        let tick = manager.get_task_status(&world);

        assert_eq!(tick.generic_item_requests, vec![12]);
        assert!(tick.hide_muddy_footprints);
        assert_eq!(manager.task_status[46], 0);
    }

    #[test]
    fn check_task_pickups_advances_ready_prompts() {
        let mut manager = fresh();
        for id in [4, 11, 25, 37, 41] {
            manager.task_status[id] = 1;
        }

        let mut world = TaskWorld::default();
        for id in [4, 11, 25, 37, 41] {
            world.students.insert(id, TaskStudent::default());
            world.prompts.insert(id, TaskPrompt::default());
        }
        world.prompts.get_mut(&25).unwrap().circle3_fill = 0.5;

        let tick = manager.check_task_pickups(&world);

        assert_eq!(manager.task_status[4], 2);
        assert_eq!(manager.task_status[11], 2);
        assert_eq!(manager.task_status[25], 1);
        assert_eq!(tick.task_phases.get(&4), Some(&5));
        assert_eq!(tick.task_phases.get(&25), None);
        assert_eq!(tick.destroyed_task_objects, vec![4, 11, 37, 41]);
        assert_eq!(tick.opinion_topics, vec!["Cats"]);
        assert_eq!(tick.learned_topics, vec![(15, 11, true)]);
        assert_eq!(tick.status_changes.get(&37), Some(&2));
    }

    #[test]
    fn check_task_pickups_skips_eighties() {
        let mut manager = fresh();
        manager.task_status[4] = 1;
        let mut world = TaskWorld::default();
        world.eighties = true;
        world.prompts.insert(4, TaskPrompt::default());

        let tick = manager.check_task_pickups(&world);

        assert_eq!(tick, TaskTick::default());
        assert_eq!(manager.task_status[4], 1);
    }

    #[test]
    fn update_task_status_modern_handles_phases_objects_and_prompts() {
        let mut manager = fresh();
        for id in [4, 8, 12, 23] {
            manager.task_status[id] = 1;
        }
        manager.task_status[38] = 2;

        let mut world = TaskWorld::default();
        world.modern_task_prompt_removed = true;
        world.task_objects.extend([4, 12]);
        for id in [4, 8, 12, 23, 38] {
            world.students.insert(id, TaskStudent::default());
        }
        world.inventory.items_collected.insert(5, 1);
        world.amai_plate_active = true;
        world.amai_plate_food = 0;
        world.inventory.american_flag = true;

        let tick = manager.update_task_status(&world);

        assert!(tick.modern_prompt_flag_changed);
        assert_eq!(tick.task_phases.get(&4), Some(&4));
        assert_eq!(tick.task_object_active.get(&4), Some(&true));
        assert_eq!(tick.task_phases.get(&8), Some(&5));
        assert_eq!(tick.task_phases.get(&12), Some(&5));
        assert_eq!(tick.task_object_active.get(&12), None);
        assert_eq!(tick.task_phases.get(&23), Some(&5));
        assert_eq!(tick.prompts_enabled.get(&23), Some(&false));
        assert_eq!(tick.task_phases.get(&38), Some(&5));

        world.inventory.american_flag = false;
        let tick = manager.update_task_status(&world);
        assert_eq!(tick.prompts_enabled.get(&23), Some(&true));
    }

    #[test]
    fn update_task_status_modern_completion_conditions() {
        let mut manager = fresh();
        for id in [21, 22, 24, 28, 36, 46, 47, 48, 49, 50, 65, 81] {
            manager.task_status[id] = 1;
        }
        manager.girls_questioned = vec![false, true, true, true, true, true];

        let mut world = TaskWorld::default();
        world.blog_known = [false, true, true, true, true];
        world.inventory.brought_carrots_to_school = true;
        world.experienced_dream = true;
        world.photos.kitten[1] = true;
        for id in [21, 22, 24, 28, 36, 46, 47, 48, 49, 50, 65, 81] {
            world.students.insert(id, TaskStudent::default());
        }
        world.students.insert(10, TaskStudent::default());
        world.students.get_mut(&10).unwrap().position = Vector3::new(1.0, 0.0, 0.0);
        world.students.get_mut(&46).unwrap().position = Vector3::ZERO;
        world.defeated_sho = true;
        world.dumbbell_near = true;
        world.muddy_footprint_child_count = 0;
        world.fixed_dummy_active = true;
        world.car_battery = Some(TaskCarBattery {
            broken: false,
            position: Vector3::new(0.0, 0.0, 1.0),
        });
        world.photos.horuda[2] = true;

        let tick = manager.update_task_status(&world);

        for id in [21, 22, 24, 28, 36, 46, 47, 48, 49, 50, 65, 81] {
            assert_eq!(tick.task_phases.get(&id), Some(&5), "task {id}");
        }

        world.students.get_mut(&65).unwrap().position = Vector3::new(9.0, 0.0, 9.0);
        let tick = manager.update_task_status(&world);
        assert_eq!(tick.task_phases.get(&65), Some(&4));
    }

    #[test]
    fn update_task_status_eighties_branch() {
        let mut manager = fresh();
        game_globals::set_eighties(true);
        manager.start(&BTreeSet::new());
        for id in [11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 79] {
            manager.task_status[id] = 1;
        }

        let mut world = TaskWorld::default();
        world.eighties = true;
        for id in [11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 79] {
            world.students.insert(id, TaskStudent::default());
        }
        world.inventory.pink_cloth = false;
        world.inventory.pink_socks = true;
        for topic in 1..=10 {
            world.opinions_learned[6][topic] = true;
        }
        world.flyers_active = true;
        world.inventory.flyers = 0;
        world.kitten_caught = true;
        world.kitten_position = Vector3::new(1.0, 0.0, 0.0);
        world.inventory.money = 1000.0;
        world.tape_melody_recording = true;
        world.books_active = true;
        world.inventory.books = 0;
        world.friends = 20;
        world.gravure_complete = true;
        world.clock_hour = 7.0;
        world.weapon_1 = Some(Vector3::new(1.0, 0.0, 0.0));
        world.students.get_mut(&79).unwrap().schedule_blocks =
            (0..8).map(|_| ScheduleBlock::default()).collect();

        let tick = manager.update_task_status(&world);

        assert!(tick.pink_sock_task);
        assert!(tick.activate_flyers_parent);
        assert!(tick.activate_kitten);
        assert!(tick.activate_books_parent);
        assert!(tick.activate_gravure_shoot);
        assert_eq!(tick.tape_player_prompt_enabled, Some(true));
        for id in [11, 12, 13, 14, 15, 16, 17, 18, 19, 20] {
            assert_eq!(tick.task_phases.get(&id), Some(&5), "task {id}");
        }
        assert_eq!(tick.schedule_blocks_to_wait, vec![79]);
        assert_eq!(tick.recompute_destinations, vec![79]);
    }

    #[test]
    fn update_task_status_eighties_custom_returns_early() {
        let mut manager = fresh();
        manager.eighties = true;
        manager.custom = true;
        manager.task_status[11] = 1;
        let mut world = TaskWorld::default();
        world.eighties = true;
        world.students.insert(11, TaskStudent::default());

        let tick = manager.update_task_status(&world);

        assert_eq!(tick, TaskTick::default());
    }

    #[test]
    fn check_task_requirement_modern() {
        let mut manager = fresh();
        let mut world = TaskWorld::default();

        world.week = 1;
        assert!(!manager.check_task_requirement(21, &world).proceed);
        world.week = 2;
        assert!(manager.check_task_requirement(21, &world).proceed);

        for id in [47, 48, 49, 50] {
            world.students.insert(
                id,
                TaskStudent {
                    friend: true,
                    ..Default::default()
                },
            );
        }
        assert!(manager.check_task_requirement(46, &world).proceed);
        world.students.get_mut(&50).unwrap().friend = false;
        assert!(!manager.check_task_requirement(46, &world).proceed);
    }

    #[test]
    fn check_task_requirement_eighties() {
        let mut manager = fresh();
        manager.eighties = true;
        let mut world = TaskWorld::default();

        let empty = manager.check_task_requirement(12, &world);
        assert!(!empty.proceed);
        assert!(empty.impossible);

        world.students.insert(
            6,
            TaskStudent {
                friend: true,
                ..Default::default()
            },
        );
        let friend = manager.check_task_requirement(12, &world);
        assert!(friend.proceed);
        assert!(!friend.impossible);

        world.grades.language = 1;
        world.grades.physical = 1;
        assert!(manager.check_task_requirement(13, &world).proceed);
        assert!(manager.check_task_requirement(14, &world).proceed);

        world.inventory.money = 500.0;
        assert!(manager.check_task_requirement(15, &world).proceed);

        world.club = ClubType::LightMusic;
        assert!(manager.check_task_requirement(16, &world).proceed);
        world.light_music_closed = true;
        assert!(manager.check_task_requirement(16, &world).impossible);

        world.grades.psychology = 5;
        assert!(manager.check_task_requirement(17, &world).proceed);

        world.friends = 10;
        assert!(manager.check_task_requirement(18, &world).proceed);
        world.friends = 0;
        world.player_globals_friends = 5;
        world.police_new_friends = 5;
        assert!(manager.check_task_requirement(18, &world).proceed);

        world.bikini_renderer = true;
        assert!(manager.check_task_requirement(19, &world).proceed);

        world.inventory.id_card = true;
        assert!(manager.check_task_requirement(20, &world).proceed);
    }

    #[test]
    fn save_task_statuses_writes_globals_and_friends() {
        let mut manager = fresh();
        manager.task_status[4] = 2;
        manager.task_status[46] = 0;

        let mut world = TaskWorld::default();
        world.students.insert(
            4,
            TaskStudent {
                friend: true,
                ..Default::default()
            },
        );
        world.students.insert(5, TaskStudent::default());

        let tick = manager.save_task_statuses(&world);

        assert_eq!(task_globals::get_task_status(4), 2);
        assert_eq!(task_globals::get_task_status(46), 0);
        assert!(player_globals::get_student_friend(4));
        assert!(!player_globals::get_student_friend(5));
        assert!(tick.saved_friend_status.contains(&(4, true)));
        assert!(tick.saved_friend_status.contains(&(5, false)));
    }
}
