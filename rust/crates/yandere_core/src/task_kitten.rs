//! Engine-independent port of `TaskKittenScript.cs`.
//!
//! The kitten from the cat task idles near its original spot, runs away when
//! the player gets close and can be picked up.  Unity's transforms, animation
//! component and `AIPath` are replaced by plain positions and fields in the
//! returned tick.

use serde::{Deserialize, Serialize};

use crate::math::Vector3;

/// Mutations produced by `TaskKittenScript.Start` / `Update` /
/// `PickDestination` / `Stop`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskKittenTick {
    /// `Quaternion.Slerp` towards the player (`transform.rotation`).
    pub look_at_yandere: bool,
    /// `Anim.CrossFade(name)`.
    pub animation: Option<&'static str>,
    /// `PickDestination()` ran this frame.
    pub pick_destination: bool,
    /// `Stop()` ran this frame.
    pub stopped: bool,
    /// `AIPath.canSearch`.
    pub can_search: Option<bool>,
    /// `AIPath.canMove`.
    pub can_move: Option<bool>,
    /// `AIPath.speed`.
    pub speed: Option<f32>,
    /// `NotificationManager.CustomText` followed by a custom notification.
    pub notification: Option<&'static str>,
    pub advice_set: bool,
    /// `Anim["A_run"].speed` set in `Start`.
    pub run_anim_speed: Option<f32>,
    /// `Anim["E_held"].speed` set in `Start`.
    pub held_anim_speed: Option<f32>,
    /// `Physics.IgnoreCollision(CharacterController, ObjectsToAvoid)`.
    pub ignore_collision: bool,
    /// The `Debug.Log("Task Kitten is now active.")` call in `Start`.
    pub logged_active: bool,
}

/// Port of `TaskKittenScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskKitten {
    /// `transform.position`.
    pub position: Vector3,
    /// `TargetDestination.position`.
    pub target_destination: Vector3,
    /// `Yandere.transform.position`.
    pub yandere_position: Vector3,
    /// `Students[RivalID].transform.position`, when that student exists.
    pub rival_position: Option<Vector3>,
    /// `transform.parent` is neither null nor `OriginalParent`.
    pub held: bool,
    pub remember_position: bool,
    pub advice: bool,
    pub caught: bool,
    /// `AIPath.canSearch`.
    pub can_search: bool,
    /// `AIPath.canMove`.
    pub can_move: bool,
    /// `AIPath.speed`.
    pub pathfinding_speed: f32,
}

impl Default for TaskKitten {
    fn default() -> Self {
        Self {
            position: Vector3::ZERO,
            target_destination: Vector3::ZERO,
            yandere_position: Vector3::ZERO,
            rival_position: None,
            held: false,
            remember_position: false,
            advice: false,
            caught: false,
            can_search: false,
            can_move: false,
            pathfinding_speed: 0.0,
        }
    }
}

impl TaskKitten {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskKittenScript.Start`.
    pub fn start(&self) -> TaskKittenTick {
        TaskKittenTick {
            run_anim_speed: Some(2.0),
            held_anim_speed: Some(0.1),
            ignore_collision: true,
            logged_active: true,
            ..Default::default()
        }
    }

    /// `TaskKittenScript.Update`.
    pub fn update(&mut self) -> TaskKittenTick {
        let mut tick = TaskKittenTick::default();

        if !self.held {
            if self.caught {
                return tick;
            }

            if self.pathfinding_speed == 0.0 {
                tick.look_at_yandere = true;
                tick.animation = Some("B_idle");

                if Vector3::distance(self.position, self.yandere_position) < 5.0 {
                    self.pick_destination();
                    tick.pick_destination = true;
                    tick.can_search = Some(self.can_search);
                    tick.can_move = Some(self.can_move);
                    tick.speed = Some(self.pathfinding_speed);
                }
            } else {
                tick.animation = Some("A_run");

                if Vector3::distance(self.position, self.target_destination) < 1.0 {
                    self.stop();
                    tick.stopped = true;
                    tick.can_search = Some(self.can_search);
                    tick.can_move = Some(self.can_move);
                    tick.speed = Some(self.pathfinding_speed);
                }
            }
        } else if !self.advice {
            if let Some(rival_position) = self.rival_position {
                if Vector3::distance(self.yandere_position, rival_position) < 1.0 {
                    self.advice = true;
                    tick.notification = Some("Put the cat down next to her.");
                    tick.advice_set = true;
                }
            }
        }

        tick
    }

    /// `TaskKittenScript.PickDestination`.
    pub fn pick_destination(&mut self) {
        let mut destination = self.target_destination;
        destination.x = if self.yandere_position.x > 0.0 {
            -44.0
        } else {
            44.0
        };
        destination.y = 0.0;
        destination.z = if self.yandere_position.z > 0.0 {
            -44.0
        } else {
            36.0
        };
        self.target_destination = destination;
        self.can_search = true;
        self.can_move = true;
        self.pathfinding_speed = 6.0;
    }

    /// `TaskKittenScript.Stop`.
    pub fn stop(&mut self) {
        self.can_search = false;
        self.can_move = false;
        self.pathfinding_speed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_configures_the_run_and_held_animations() {
        let kitten = TaskKitten::new();

        let tick = kitten.start();

        assert_eq!(tick.run_anim_speed, Some(2.0));
        assert_eq!(tick.held_anim_speed, Some(0.1));
        assert!(tick.ignore_collision);
        assert!(tick.logged_active);
    }

    #[test]
    fn idle_kitten_looks_at_the_player_and_bolts_when_close() {
        let mut kitten = TaskKitten::new();
        kitten.position = Vector3::new(10.0, 0.0, 10.0);
        kitten.yandere_position = Vector3::new(12.0, 0.0, 12.0);

        let tick = kitten.update();

        assert!(tick.look_at_yandere);
        assert_eq!(tick.animation, Some("B_idle"));
        assert!(tick.pick_destination);
        assert_eq!(tick.can_search, Some(true));
        assert_eq!(tick.can_move, Some(true));
        assert_eq!(tick.speed, Some(6.0));
        assert_eq!(kitten.target_destination, Vector3::new(-44.0, 0.0, -44.0));
        assert_eq!(kitten.pathfinding_speed, 6.0);
    }

    #[test]
    fn idle_kitten_waits_until_the_player_is_within_five_units() {
        let mut kitten = TaskKitten::new();
        kitten.position = Vector3::new(10.0, 0.0, 10.0);
        kitten.yandere_position = Vector3::new(15.0, 0.0, 10.0);

        let tick = kitten.update();

        assert!(tick.look_at_yandere);
        assert_eq!(tick.animation, Some("B_idle"));
        assert!(!tick.pick_destination);
        assert_eq!(kitten.target_destination, Vector3::ZERO);
        assert_eq!(kitten.pathfinding_speed, 0.0);
    }

    #[test]
    fn pick_destination_uses_the_opposite_corner_of_the_player() {
        let mut kitten = TaskKitten::new();

        kitten.yandere_position = Vector3::new(1.0, 0.0, 1.0);
        kitten.pick_destination();
        assert_eq!(kitten.target_destination, Vector3::new(-44.0, 0.0, -44.0));

        kitten.yandere_position = Vector3::new(-1.0, 0.0, 1.0);
        kitten.pick_destination();
        assert_eq!(kitten.target_destination, Vector3::new(44.0, 0.0, -44.0));

        kitten.yandere_position = Vector3::new(1.0, 0.0, -1.0);
        kitten.pick_destination();
        assert_eq!(kitten.target_destination, Vector3::new(-44.0, 0.0, 36.0));

        kitten.yandere_position = Vector3::new(-1.0, 0.0, -1.0);
        kitten.pick_destination();
        assert_eq!(kitten.target_destination, Vector3::new(44.0, 0.0, 36.0));
    }

    #[test]
    fn running_kitten_stops_at_its_destination() {
        let mut kitten = TaskKitten::new();
        kitten.pathfinding_speed = 6.0;
        kitten.can_search = true;
        kitten.can_move = true;
        kitten.position = Vector3::new(-44.0, 0.0, -44.0);
        kitten.target_destination = Vector3::new(-44.0, 0.0, -44.0);

        let tick = kitten.update();

        assert_eq!(tick.animation, Some("A_run"));
        assert!(tick.stopped);
        assert_eq!(tick.can_search, Some(false));
        assert_eq!(tick.can_move, Some(false));
        assert_eq!(tick.speed, Some(0.0));
        assert_eq!(kitten.pathfinding_speed, 0.0);
    }

    #[test]
    fn running_kitten_keeps_running_while_far_from_its_destination() {
        let mut kitten = TaskKitten::new();
        kitten.pathfinding_speed = 6.0;
        kitten.position = Vector3::new(0.0, 0.0, 0.0);
        kitten.target_destination = Vector3::new(-44.0, 0.0, -44.0);

        let tick = kitten.update();

        assert_eq!(tick.animation, Some("A_run"));
        assert!(!tick.stopped);
        assert_eq!(kitten.pathfinding_speed, 6.0);
    }

    #[test]
    fn caught_kitten_does_not_move() {
        let mut kitten = TaskKitten::new();
        kitten.caught = true;
        kitten.position = Vector3::new(10.0, 0.0, 10.0);
        kitten.yandere_position = Vector3::new(10.0, 0.0, 10.0);

        let tick = kitten.update();

        assert_eq!(tick, TaskKittenTick::default());
        assert_eq!(kitten.pathfinding_speed, 0.0);
    }

    #[test]
    fn held_kitten_warns_once_when_the_player_is_next_to_the_rival() {
        let mut kitten = TaskKitten::new();
        kitten.held = true;
        kitten.yandere_position = Vector3::new(5.0, 0.0, 5.0);
        kitten.rival_position = Some(Vector3::new(5.5, 0.0, 5.0));

        let tick = kitten.update();
        assert_eq!(tick.notification, Some("Put the cat down next to her."));
        assert!(tick.advice_set);
        assert!(kitten.advice);

        let tick = kitten.update();
        assert_eq!(tick, TaskKittenTick::default());
    }

    #[test]
    fn held_kitten_waits_when_the_rival_is_missing_or_far_away() {
        let mut kitten = TaskKitten::new();
        kitten.held = true;
        kitten.yandere_position = Vector3::new(5.0, 0.0, 5.0);

        let tick = kitten.update();
        assert_eq!(tick, TaskKittenTick::default());
        assert!(!kitten.advice);

        kitten.rival_position = Some(Vector3::new(7.0, 0.0, 5.0));
        let tick = kitten.update();
        assert_eq!(tick, TaskKittenTick::default());
        assert!(!kitten.advice);
    }
}
