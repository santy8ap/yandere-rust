//! Engine-independent port of `GenericEightiesTaskScript.cs`.
//!
//! In 1980s mode most students share one of several generic side-quests.
//! This component handles the interaction at the quest prop: it checks that
//! the requested item has been collected, applies type-specific requirements
//! (cloth, a busy student, ...), plays the short give-item animation and then
//! records the completed item.
//!
//! Unity transforms, renderers, audio and prompt widgets are exposed through
//! [`GenericEightiesTaskTick`].

use serde::{Deserialize, Serialize};

use crate::globals::game_globals;
use crate::math::Vector3;

/// One student inspected by the type-4 "she's busy" check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenericTaskStudent {
    pub present: bool,
    pub seeking_medicine: bool,
    pub alarmed: bool,
    pub investigating: bool,
    pub investigating_blood_pool: bool,
    pub returning_misplaced_weapon: bool,
}

impl GenericTaskStudent {
    pub fn busy(&self) -> bool {
        self.present
            && (self.seeking_medicine
                || self.alarmed
                || self.investigating
                || self.investigating_blood_pool
                || self.returning_misplaced_weapon)
    }
}

/// Scene/player state inspected by one `GenericEightiesTaskScript.Update`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenericEightiesTaskWorld {
    /// `Yandere.Inventory.ItemsRequested[Type]`.
    pub requested: i32,
    /// `Yandere.Inventory.ItemsCollected[Type]`.
    pub collected: i32,
    /// `Yandere.Inventory.Cloth`.
    pub cloth: i32,
    pub chased: bool,
    pub chasers: i32,
    pub yandere_vision: bool,
    pub noticed: bool,
    /// `StudentManager.Students[1..100]`, for the type-4 busy check.
    pub students: Vec<GenericTaskStudent>,
    /// `Prop.transform.position`; `None` models a null `Prop`.
    pub prop_position: Option<Vector3>,
    /// `PropDestination.position`.
    pub prop_destination: Vector3,
    /// `Destination.position`; `None` models a null `Destination`.
    pub destination_position: Option<Vector3>,
    pub yandere_position: Vector3,
    pub yandere_hips_position: Vector3,
    /// `MyStudent.transform.position`; `None` models a null `MyStudent`.
    pub student_position: Option<Vector3>,
    /// `MyStudent.Hips.transform.position`.
    pub student_hips_position: Option<Vector3>,
    /// `Prompt.Circle[0].fillAmount`.
    pub prompt_circle0_fill: f32,
    pub delta: f32,
    /// `MyAudio != null`.
    pub my_audio_present: bool,
}

impl Default for GenericEightiesTaskWorld {
    fn default() -> Self {
        Self {
            requested: 0,
            collected: 0,
            cloth: 0,
            chased: false,
            chasers: 0,
            yandere_vision: false,
            noticed: false,
            students: Vec::new(),
            prop_position: None,
            prop_destination: Vector3::ZERO,
            destination_position: None,
            yandere_position: Vector3::ZERO,
            yandere_hips_position: Vector3::ZERO,
            student_position: None,
            student_hips_position: None,
            prompt_circle0_fill: 1.0,
            delta: 0.0,
            my_audio_present: false,
        }
    }
}

/// Presentation changes produced by `Start` / `Update` / `End` /
/// `CompleteTask` / `Disable`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenericEightiesTaskTick {
    pub prompt_collider_enabled: Option<bool>,
    pub prompt_enabled: Option<bool>,
    pub prompt_hidden: bool,
    /// `Prompt.Circle[0].fillAmount = 1f`.
    pub prompt_fill_reset: bool,
    /// `Yandere.EmptyHands()`.
    pub empty_hands: bool,
    pub yandere_vision: Option<bool>,
    pub reset_yandere_effects: bool,
    pub life_note_pen_active: Option<bool>,
    /// New `Inventory.Cloth` value after consuming one cloth.
    pub cloth: Option<i32>,
    /// Every `NotificationManager.DisplayNotification(Custom)` in this frame.
    pub notifications: Vec<String>,
    pub complete_task: bool,
    /// `(Type, new ItemsCollected[Type])`.
    pub items_collected: Option<(i32, i32)>,
    pub prop_position: Option<Vector3>,
    pub student_routine: Option<bool>,
    pub student_animation: Option<&'static str>,
    pub task_timer: Option<f32>,
    pub model_active: Option<bool>,
    pub paintbrush_active: Option<bool>,
    pub palette_active: Option<bool>,
    pub paintings: Option<i32>,
    /// Index into `OriginalArt`.
    pub original_art: Option<usize>,
    /// Index into `FixedArt`.
    pub fixed_art: Option<usize>,
    pub original_painting_alpha: Option<f32>,
    pub fixed_painting_alpha: Option<f32>,
    pub controller_radius: Option<f32>,
    pub character_animation_speed: Option<f32>,
    pub can_move: Option<bool>,
    pub animate: Option<bool>,
    pub suspicious_action_timer: Option<f32>,
    pub theft_timer: Option<f32>,
    pub audio_play: bool,
    /// `Destination != null`: face `Destination.rotation`.
    pub face_destination: bool,
    /// `LookRotation` direction towards the student's hips.
    pub yandere_look_direction: Option<Vector3>,
    /// `Yandere.MoveTowardsTarget(Destination.position)`.
    pub move_towards: Option<Vector3>,
    /// `MyStudent` looks towards the player's hips.
    pub student_look_direction: Option<Vector3>,
    /// `Yandere.CharacterAnimation.CrossFade(TaskAnim)`.
    pub character_animation: Option<String>,
    pub ended: bool,
    pub component_active: Option<bool>,
    pub started: bool,
}

impl GenericEightiesTaskTick {
    fn merge(&mut self, other: Self) {
        fn keep<T>(target: &mut Option<T>, value: Option<T>) {
            if value.is_some() {
                *target = value;
            }
        }

        keep(
            &mut self.prompt_collider_enabled,
            other.prompt_collider_enabled,
        );
        keep(&mut self.prompt_enabled, other.prompt_enabled);
        self.prompt_hidden |= other.prompt_hidden;
        self.prompt_fill_reset |= other.prompt_fill_reset;
        self.empty_hands |= other.empty_hands;
        keep(&mut self.yandere_vision, other.yandere_vision);
        self.reset_yandere_effects |= other.reset_yandere_effects;
        keep(&mut self.life_note_pen_active, other.life_note_pen_active);
        keep(&mut self.cloth, other.cloth);
        self.notifications.extend(other.notifications);
        self.complete_task |= other.complete_task;
        keep(&mut self.items_collected, other.items_collected);
        keep(&mut self.prop_position, other.prop_position);
        keep(&mut self.student_routine, other.student_routine);
        keep(&mut self.student_animation, other.student_animation);
        keep(&mut self.task_timer, other.task_timer);
        keep(&mut self.model_active, other.model_active);
        keep(&mut self.paintbrush_active, other.paintbrush_active);
        keep(&mut self.palette_active, other.palette_active);
        keep(&mut self.paintings, other.paintings);
        keep(&mut self.original_art, other.original_art);
        keep(&mut self.fixed_art, other.fixed_art);
        keep(
            &mut self.original_painting_alpha,
            other.original_painting_alpha,
        );
        keep(&mut self.fixed_painting_alpha, other.fixed_painting_alpha);
        keep(&mut self.controller_radius, other.controller_radius);
        keep(
            &mut self.character_animation_speed,
            other.character_animation_speed,
        );
        keep(&mut self.can_move, other.can_move);
        keep(&mut self.animate, other.animate);
        keep(
            &mut self.suspicious_action_timer,
            other.suspicious_action_timer,
        );
        keep(&mut self.theft_timer, other.theft_timer);
        self.audio_play |= other.audio_play;
        self.face_destination |= other.face_destination;
        keep(
            &mut self.yandere_look_direction,
            other.yandere_look_direction,
        );
        keep(&mut self.move_towards, other.move_towards);
        keep(
            &mut self.student_look_direction,
            other.student_look_direction,
        );
        keep(&mut self.character_animation, other.character_animation);
        self.ended |= other.ended;
        keep(&mut self.component_active, other.component_active);
        self.started |= other.started;
    }
}

/// Port of `GenericEightiesTaskScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenericEightiesTask {
    pub task_type: i32,
    pub completion_text: String,
    pub task_anim: String,
    pub suspicious: bool,
    /// `Animation`: play the give-item animation before completing.
    pub animation: bool,
    pub task_timer: f32,
    pub origin: Vector3,
    pub paintings: i32,
    pub animate: bool,
    pub prompt_enabled: bool,
    pub prompt_collider_enabled: bool,
    pub component_active: bool,
    pub fixed_painting_alpha: f32,
    pub original_painting_alpha: f32,
    pub started: bool,
}

impl Default for GenericEightiesTask {
    fn default() -> Self {
        Self {
            task_type: 0,
            completion_text: String::new(),
            task_anim: String::new(),
            suspicious: false,
            animation: false,
            task_timer: 0.0,
            origin: Vector3::ZERO,
            paintings: 0,
            animate: false,
            prompt_enabled: true,
            prompt_collider_enabled: true,
            component_active: true,
            fixed_painting_alpha: 0.0,
            original_painting_alpha: 0.0,
            started: false,
        }
    }
}

impl GenericEightiesTask {
    pub fn new(task_type: i32) -> Self {
        Self {
            task_type,
            ..Self::default()
        }
    }

    /// `GenericEightiesTaskScript.Start`.
    pub fn start(&mut self, world: &GenericEightiesTaskWorld) -> GenericEightiesTaskTick {
        self.started = true;
        let mut tick = GenericEightiesTaskTick {
            started: true,
            ..Default::default()
        };

        if let Some(prop_position) = world.prop_position {
            self.origin = prop_position;
        }

        if !game_globals::eighties() {
            self.prompt_enabled = false;
            self.component_active = false;
            tick.prompt_enabled = Some(false);
            tick.prompt_hidden = true;
            tick.component_active = Some(false);
        }

        self.prompt_collider_enabled = false;
        tick.prompt_collider_enabled = Some(false);
        tick
    }

    /// `GenericEightiesTaskScript.Update`.
    pub fn update(&mut self, world: &GenericEightiesTaskWorld) -> GenericEightiesTaskTick {
        let mut tick = GenericEightiesTaskTick::default();
        if !self.component_active {
            return tick;
        }

        if world.requested > world.collected {
            self.prompt_collider_enabled = true;
            self.prompt_enabled = true;
            tick.prompt_collider_enabled = Some(true);
            tick.prompt_enabled = Some(true);

            if world.prompt_circle0_fill == 0.0 {
                tick.prompt_fill_reset = true;

                if !world.chased && world.chasers == 0 {
                    tick.empty_hands = true;

                    if world.yandere_vision {
                        tick.yandere_vision = Some(false);
                        tick.reset_yandere_effects = true;
                    }

                    let mut blocked = false;
                    match self.task_type {
                        1 => tick.life_note_pen_active = Some(true),
                        3 => {
                            if world.cloth == 0 {
                                tick.notifications
                                    .push("Grab some nearby cloth first!".to_owned());
                                blocked = true;
                            } else {
                                tick.cloth = Some(world.cloth - 1);
                            }
                        }
                        4 => {
                            for student in &world.students {
                                if student.busy() {
                                    tick.notifications
                                        .push("She's busy! Wait a moment!".to_owned());
                                    blocked = true;
                                }
                            }
                        }
                        _ => {}
                    }

                    if !blocked {
                        if !self.animation {
                            self.apply_complete_task(world.collected, &mut tick);
                        } else {
                            if world.prop_position.is_some() {
                                tick.prop_position = Some(world.prop_destination);
                            }
                            if world.student_position.is_some() {
                                tick.student_routine = Some(false);
                                tick.student_animation = Some("f02_giveItem_00");
                                self.task_timer = 3.0;
                                tick.task_timer = Some(3.0);
                            }
                            match self.task_type {
                                6 => tick.model_active = Some(true),
                                8 => {
                                    tick.paintbrush_active = Some(true);
                                    tick.palette_active = Some(true);
                                    self.paintings += 1;
                                    tick.paintings = Some(self.paintings);
                                    tick.original_art = Some(self.paintings as usize);
                                    tick.fixed_art = Some(self.paintings as usize);
                                    self.original_painting_alpha = 1.0;
                                    tick.original_painting_alpha = Some(1.0);
                                }
                                9 => tick.controller_radius = Some(0.1),
                                _ => {}
                            }
                            if self.task_anim == "f02_studentPickUp_00" {
                                tick.character_animation_speed = Some(0.8);
                            }
                            tick.can_move = Some(false);
                            self.animate = true;
                            tick.animate = Some(true);
                            if self.suspicious {
                                tick.suspicious_action_timer = Some(1.0);
                                if self.task_type == 7 {
                                    tick.theft_timer = Some(1.0);
                                }
                            }
                            if world.my_audio_present {
                                tick.audio_play = true;
                            }
                        }
                    }
                }
            }
        } else if self.prompt_enabled {
            self.prompt_collider_enabled = false;
            self.prompt_enabled = false;
            tick.prompt_collider_enabled = Some(false);
            tick.prompt_enabled = Some(false);
            tick.prompt_hidden = true;
        }

        if !self.animate {
            return tick;
        }

        if self.task_type == 8 {
            self.fixed_painting_alpha += world.delta * 0.2;
            tick.fixed_painting_alpha = Some(self.fixed_painting_alpha);
        }

        tick.character_animation = Some(self.task_anim.clone());

        if let Some(destination) = world.destination_position {
            tick.face_destination = true;
            tick.move_towards = Some(destination);
        } else if let (Some(student_position), Some(hips)) =
            (world.student_position, world.student_hips_position)
        {
            let target = Vector3::new(hips.x, student_position.y, hips.z);
            tick.yandere_look_direction = Some(Vector3::new(
                target.x - world.yandere_position.x,
                target.y - world.yandere_position.y,
                target.z - world.yandere_position.z,
            ));
        }

        if let (Some(student_position), Some(_)) =
            (world.student_position, world.student_hips_position)
        {
            let target = Vector3::new(
                world.yandere_hips_position.x,
                student_position.y,
                world.yandere_hips_position.z,
            );
            tick.student_look_direction = Some(Vector3::new(
                target.x - student_position.x,
                target.y - student_position.y,
                target.z - student_position.z,
            ));
        }

        self.task_timer += world.delta;
        tick.task_timer = Some(self.task_timer);

        if self.task_timer > 5.0 {
            if world.prop_position.is_some() {
                tick.prop_position = Some(self.origin);
            }
            if world.student_position.is_some() {
                tick.student_routine = Some(true);
            }
            tick.can_move = Some(true);
            tick.merge(self.end());
            self.apply_complete_task(world.collected, &mut tick);
        }

        if world.noticed {
            tick.merge(self.end());
        }

        tick
    }

    /// `GenericEightiesTaskScript.End`.
    pub fn end(&mut self) -> GenericEightiesTaskTick {
        let mut tick = GenericEightiesTaskTick {
            ended: true,
            ..Default::default()
        };

        if self.task_type == 9 {
            tick.controller_radius = Some(0.2);
        }

        tick.suspicious_action_timer = Some(0.0);
        self.animate = false;
        tick.animate = Some(false);
        self.task_timer = 0.0;
        tick.task_timer = Some(0.0);
        tick.life_note_pen_active = Some(false);
        tick.paintbrush_active = Some(false);
        tick.palette_active = Some(false);

        if self.task_type == 6 {
            tick.model_active = Some(false);
        }

        if self.task_type == 8 {
            self.original_painting_alpha = 0.0;
            self.fixed_painting_alpha = 0.0;
            tick.original_painting_alpha = Some(0.0);
            tick.fixed_painting_alpha = Some(0.0);
        }

        tick
    }

    /// `GenericEightiesTaskScript.CompleteTask`.
    pub fn complete_task(&mut self, collected: i32) -> GenericEightiesTaskTick {
        let mut tick = GenericEightiesTaskTick::default();
        self.apply_complete_task(collected, &mut tick);
        tick
    }

    fn apply_complete_task(&mut self, collected: i32, tick: &mut GenericEightiesTaskTick) {
        tick.complete_task = true;
        tick.items_collected = Some((self.task_type, collected + 1));
        tick.notifications.push(self.completion_text.clone());
    }

    /// `GenericEightiesTaskScript.Disable`.
    pub fn disable(&mut self) -> GenericEightiesTaskTick {
        self.prompt_collider_enabled = false;
        self.prompt_enabled = false;
        self.component_active = false;

        GenericEightiesTaskTick {
            prompt_collider_enabled: Some(false),
            prompt_enabled: Some(false),
            prompt_hidden: true,
            component_active: Some(false),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    fn ready_world() -> GenericEightiesTaskWorld {
        GenericEightiesTaskWorld {
            requested: 1,
            collected: 0,
            prompt_circle0_fill: 0.0,
            delta: 0.1,
            ..Default::default()
        }
    }

    fn active_task(task_type: i32) -> GenericEightiesTask {
        GenericEightiesTask::new(task_type)
    }

    #[test]
    fn modern_mode_start_disables_the_component() {
        prefs::reset();
        game_globals::set_eighties(false);
        let mut task = GenericEightiesTask::new(1);
        let world = GenericEightiesTaskWorld {
            prop_position: Some(Vector3::new(1.0, 2.0, 3.0)),
            ..Default::default()
        };

        let tick = task.start(&world);

        assert!(tick.started);
        assert_eq!(tick.prompt_enabled, Some(false));
        assert_eq!(tick.prompt_collider_enabled, Some(false));
        assert!(tick.prompt_hidden);
        assert_eq!(tick.component_active, Some(false));
        assert!(!task.component_active);
        assert!(!task.prompt_enabled);
        assert_eq!(task.origin, Vector3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn eighties_start_keeps_the_component_but_disables_the_collider() {
        prefs::reset();
        game_globals::set_eighties(true);
        let mut task = GenericEightiesTask::new(1);
        let world = GenericEightiesTaskWorld {
            prop_position: Some(Vector3::new(1.0, 2.0, 3.0)),
            ..Default::default()
        };

        let tick = task.start(&world);

        assert!(tick.started);
        assert_eq!(tick.prompt_enabled, None);
        assert_eq!(tick.prompt_collider_enabled, Some(false));
        assert!(!tick.prompt_hidden);
        assert_eq!(tick.component_active, None);
        assert!(task.component_active);
        assert!(task.prompt_enabled);
        assert_eq!(task.origin, Vector3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn requested_item_enables_the_prompt_and_an_extra_item_disables_it() {
        let mut task = active_task(1);
        let mut world = GenericEightiesTaskWorld {
            requested: 2,
            collected: 1,
            prompt_circle0_fill: 1.0,
            ..Default::default()
        };

        let tick = task.update(&world);
        assert_eq!(tick.prompt_enabled, Some(true));
        assert_eq!(tick.prompt_collider_enabled, Some(true));
        assert!(!tick.prompt_fill_reset);

        world.requested = 1;
        let tick = task.update(&world);
        assert_eq!(tick.prompt_enabled, Some(false));
        assert_eq!(tick.prompt_collider_enabled, Some(false));
        assert!(tick.prompt_hidden);
        assert!(!task.prompt_enabled);
    }

    #[test]
    fn type_one_shows_the_life_note_pen_and_completes_the_task() {
        let mut task = active_task(1);
        task.completion_text = "Thanks for the note!".to_owned();
        let world = ready_world();

        let tick = task.update(&world);

        assert!(tick.prompt_fill_reset);
        assert!(tick.empty_hands);
        assert_eq!(tick.life_note_pen_active, Some(true));
        assert!(tick.complete_task);
        assert_eq!(tick.items_collected, Some((1, 1)));
        assert_eq!(tick.notifications, vec!["Thanks for the note!"]);
    }

    #[test]
    fn type_three_requires_and_consumes_cloth() {
        let mut task = active_task(3);
        task.completion_text = "Thanks for the cloth!".to_owned();
        let mut world = ready_world();

        let tick = task.update(&world);
        assert_eq!(tick.notifications, vec!["Grab some nearby cloth first!"]);
        assert!(!tick.complete_task);
        assert_eq!(tick.cloth, None);

        world.cloth = 2;
        let tick = task.update(&world);
        assert_eq!(tick.cloth, Some(1));
        assert!(tick.complete_task);
        assert_eq!(tick.notifications, vec!["Thanks for the cloth!"]);
    }

    #[test]
    fn type_four_waits_while_a_student_is_busy() {
        let mut task = active_task(4);
        let mut world = ready_world();
        world.students = vec![
            GenericTaskStudent::default(),
            GenericTaskStudent {
                present: true,
                investigating: true,
                ..Default::default()
            },
        ];

        let tick = task.update(&world);
        assert_eq!(tick.notifications, vec!["She's busy! Wait a moment!"]);
        assert!(!tick.complete_task);

        world.students[1].investigating = false;
        let tick = task.update(&world);
        assert!(tick.complete_task);
    }

    #[test]
    fn a_chased_player_cannot_start_the_task() {
        let mut task = active_task(1);
        let mut world = ready_world();
        world.chased = true;

        let tick = task.update(&world);

        assert!(tick.prompt_fill_reset);
        assert!(!tick.empty_hands);
        assert!(!tick.complete_task);
        assert_eq!(tick.life_note_pen_active, None);
    }

    #[test]
    fn animated_task_moves_the_prop_and_starts_the_give_item_animation() {
        let mut task = active_task(6);
        task.animation = true;
        task.task_anim = "f02_giveItem_00".to_owned();
        let mut world = ready_world();
        world.prop_position = Some(Vector3::new(1.0, 0.0, 1.0));
        world.prop_destination = Vector3::new(2.0, 0.0, 2.0);
        world.student_position = Some(Vector3::new(3.0, 0.0, 3.0));
        world.student_hips_position = Some(Vector3::new(3.0, 1.0, 3.0));
        world.destination_position = Some(Vector3::new(4.0, 0.0, 4.0));
        world.my_audio_present = true;

        let tick = task.update(&world);

        assert_eq!(tick.prop_position, Some(Vector3::new(2.0, 0.0, 2.0)));
        assert_eq!(tick.student_routine, Some(false));
        assert_eq!(tick.student_animation, Some("f02_giveItem_00"));
        assert_eq!(tick.task_timer, Some(3.0 + 0.1));
        assert_eq!(tick.model_active, Some(true));
        assert_eq!(tick.can_move, Some(false));
        assert_eq!(tick.animate, Some(true));
        assert!(tick.audio_play);
        assert!(tick.face_destination);
        assert_eq!(tick.move_towards, Some(Vector3::new(4.0, 0.0, 4.0)));
        assert_eq!(tick.character_animation.as_deref(), Some("f02_giveItem_00"));
        assert!(task.animate);
        assert_eq!(task.task_timer, 3.1);
    }

    #[test]
    fn animated_task_faces_the_student_when_there_is_no_destination() {
        let mut task = active_task(6);
        task.animation = true;
        let mut world = ready_world();
        world.student_position = Some(Vector3::new(3.0, 0.0, 3.0));
        world.student_hips_position = Some(Vector3::new(3.0, 1.0, 3.0));
        world.yandere_position = Vector3::new(0.0, 0.0, 0.0);
        world.yandere_hips_position = Vector3::new(0.0, 1.0, 0.0);

        let tick = task.update(&world);

        assert!(!tick.face_destination);
        assert_eq!(
            tick.yandere_look_direction,
            Some(Vector3::new(3.0, 0.0, 3.0))
        );
        assert_eq!(
            tick.student_look_direction,
            Some(Vector3::new(-3.0, 0.0, -3.0))
        );
    }

    #[test]
    fn type_eight_starts_the_painting_and_fades_the_fixed_copy() {
        let mut task = active_task(8);
        task.animation = true;
        let mut world = ready_world();
        world.delta = 0.5;

        let tick = task.update(&world);

        assert_eq!(tick.paintings, Some(1));
        assert_eq!(tick.original_art, Some(1));
        assert_eq!(tick.fixed_art, Some(1));
        assert_eq!(tick.original_painting_alpha, Some(1.0));
        assert_eq!(tick.fixed_painting_alpha, Some(0.1));
        assert_eq!(tick.paintbrush_active, Some(true));
        assert_eq!(tick.palette_active, Some(true));
        assert_eq!(task.fixed_painting_alpha, 0.1);

        world.prompt_circle0_fill = 1.0;
        let tick = task.update(&world);
        assert_eq!(tick.fixed_painting_alpha, Some(0.2));
    }

    #[test]
    fn suspicious_type_seven_starts_the_theft_timer() {
        let mut task = active_task(7);
        task.animation = true;
        task.suspicious = true;
        let world = ready_world();

        let tick = task.update(&world);

        assert_eq!(tick.suspicious_action_timer, Some(1.0));
        assert_eq!(tick.theft_timer, Some(1.0));
    }

    #[test]
    fn pickup_animation_sets_the_slower_animation_speed() {
        let mut task = active_task(6);
        task.animation = true;
        task.task_anim = "f02_studentPickUp_00".to_owned();
        let world = ready_world();

        let tick = task.update(&world);

        assert_eq!(tick.character_animation_speed, Some(0.8));
    }

    #[test]
    fn animated_task_restores_everything_after_five_seconds() {
        let mut task = active_task(6);
        task.animation = true;
        task.animate = true;
        task.task_timer = 4.9;
        task.origin = Vector3::new(1.0, 0.0, 1.0);
        task.completion_text = "Done!".to_owned();
        let mut world = GenericEightiesTaskWorld {
            requested: 1,
            collected: 0,
            prompt_circle0_fill: 1.0,
            delta: 0.2,
            prop_position: Some(Vector3::new(2.0, 0.0, 2.0)),
            student_position: Some(Vector3::new(3.0, 0.0, 3.0)),
            student_hips_position: Some(Vector3::new(3.0, 1.0, 3.0)),
            ..Default::default()
        };

        let tick = task.update(&world);

        assert_eq!(tick.prop_position, Some(Vector3::new(1.0, 0.0, 1.0)));
        assert_eq!(tick.student_routine, Some(true));
        assert_eq!(tick.can_move, Some(true));
        assert_eq!(tick.model_active, Some(false));
        assert_eq!(tick.animate, Some(false));
        assert_eq!(tick.task_timer, Some(0.0));
        assert!(tick.ended);
        assert!(tick.complete_task);
        assert_eq!(tick.items_collected, Some((6, 1)));
        assert_eq!(tick.notifications, vec!["Done!"]);
        assert!(!task.animate);
        assert_eq!(task.task_timer, 0.0);

        // A second update no longer animates or completes the task again.
        world.prompt_circle0_fill = 1.0;
        world.delta = 0.1;
        let tick = task.update(&world);
        assert!(!tick.animate.is_some_and(|animate| animate));
        assert!(!tick.complete_task);
    }

    #[test]
    fn noticing_the_player_ends_the_animation_without_completing() {
        let mut task = active_task(6);
        task.animation = true;
        task.animate = true;
        task.task_timer = 4.0;
        let mut world = GenericEightiesTaskWorld {
            requested: 1,
            collected: 0,
            prompt_circle0_fill: 1.0,
            delta: 0.1,
            noticed: true,
            ..Default::default()
        };

        let tick = task.update(&world);

        assert!(tick.ended);
        assert_eq!(tick.animate, Some(false));
        assert_eq!(tick.model_active, Some(false));
        assert_eq!(tick.can_move, None);
        assert!(!tick.complete_task);
        assert!(!task.animate);

        world.noticed = false;
        let tick = task.update(&world);
        assert!(!tick.ended);
    }

    #[test]
    fn type_nine_changes_and_restores_the_controller_radius() {
        let mut task = active_task(9);
        task.animation = true;
        let mut world = ready_world();

        let tick = task.update(&world);
        assert_eq!(tick.controller_radius, Some(0.1));

        task.task_timer = 4.9;
        world.prompt_circle0_fill = 1.0;
        world.delta = 0.2;
        let tick = task.update(&world);
        assert_eq!(tick.controller_radius, Some(0.2));
    }

    #[test]
    fn disable_hides_the_prompt_and_deactivates_the_component() {
        let mut task = active_task(1);

        let tick = task.disable();

        assert_eq!(tick.prompt_collider_enabled, Some(false));
        assert_eq!(tick.prompt_enabled, Some(false));
        assert!(tick.prompt_hidden);
        assert_eq!(tick.component_active, Some(false));
        assert!(!task.prompt_enabled);
        assert!(!task.prompt_collider_enabled);
        assert!(!task.component_active);
    }

    #[test]
    fn complete_task_reports_the_incremented_item_count() {
        let mut task = active_task(3);
        task.completion_text = "Cloth delivered!".to_owned();

        let tick = task.complete_task(4);

        assert!(tick.complete_task);
        assert_eq!(tick.items_collected, Some((3, 5)));
        assert_eq!(tick.notifications, vec!["Cloth delivered!"]);
    }
}
