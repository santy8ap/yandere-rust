//! Following a [`Schedule`]: resolve the active entry, walk to it, and
//! override that with watching or fleeing when the NPC is alarmed.

use std::collections::HashMap;

use bevy::prelude::*;

use yandere_core::sim::awareness::AwarenessState;
use yandere_core::sim::schedule::{Activity, LocationKey, Schedule, ScheduleEntry, TimeOfDay};

use super::perception::{self, NpcAwareness, Vision};
use crate::clock::GameClock;
use crate::player::Player;

const WALK_SPEED: f32 = 1.4;
const FLEE_SPEED: f32 = 4.5;
/// Close enough to the destination to stop walking.
const ARRIVE_RADIUS: f32 = 0.3;
const CAMPUS_HALF_EXTENT: f32 = 40.0;
const NPC_HEIGHT: f32 = 0.8;

/// Marker for schedule-driven NPCs.  Pulls in everything the AI systems
/// query, so spawning `(Npc, NpcSchedule(..))` is enough.
#[derive(Component, Debug, Default)]
#[require(Transform, Routine, NpcAwareness, Vision)]
pub struct Npc;

#[derive(Component, Debug, Clone)]
pub struct NpcSchedule(pub Schedule);

/// What the schedule asks of the NPC right now.  Written by
/// `follow_schedule` only when the active entry changes.
#[derive(Component, Debug, Default)]
pub struct Routine {
    entry: Option<usize>,
    #[expect(dead_code, reason = "for animation/interaction systems that don't exist yet")]
    pub activity: Option<Activity>,
    pub destination: Option<Vec3>,
}

/// The clock as the AI sees it.  Decouples routines from the clock
/// implementation: only [`sync_world_time`] knows where time comes from.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WorldTime(pub TimeOfDay);

/// Where each [`LocationKey`] is in the current level.
#[derive(Resource, Debug, Default)]
pub struct Waypoints(HashMap<LocationKey, Vec3>);

impl Waypoints {
    pub fn insert(&mut self, key: impl Into<String>, position: Vec3) {
        self.0.insert(LocationKey::new(key), position);
    }

    pub fn get(&self, key: &LocationKey) -> Option<Vec3> {
        self.0.get(key).copied()
    }
}

pub(super) fn sync_world_time(clock: Res<GameClock>, mut world: ResMut<WorldTime>) {
    world.set_if_neq(WorldTime(TimeOfDay::from_minutes_f32(
        clock.clock.present_time(),
    )));
}

pub(super) fn follow_schedule(
    time: Res<WorldTime>,
    waypoints: Res<Waypoints>,
    mut npcs: Query<(&Name, &NpcSchedule, &mut Routine)>,
) {
    for (name, schedule, mut routine) in &mut npcs {
        let index = schedule.0.active_index(time.0);
        if index == routine.entry {
            continue;
        }
        let entry = index.and_then(|i| schedule.0.entry(i));
        let destination = entry.and_then(|entry| {
            let position = waypoints.get(&entry.location);
            if position.is_none() {
                warn!("{name}: unknown location {:?}", entry.location);
            }
            position
        });
        if let Some(entry) = entry {
            info!("{} {name} → {} ({:?})", time.0, entry.location, entry.activity);
        }
        *routine = Routine {
            entry: index,
            activity: entry.map(|entry| entry.activity),
            destination,
        };
    }
}

pub(super) fn move_npcs(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Npc>)>,
    mut npcs: Query<(&Routine, &NpcAwareness, &mut Transform), With<Npc>>,
) {
    let dt = time.delta_secs();
    let player = player.single().ok().map(|transform| transform.translation);
    for (routine, awareness, mut transform) in &mut npcs {
        match (awareness.0.state(), player) {
            (AwarenessState::Scared, Some(threat)) => flee(&mut transform, threat, dt),
            (AwarenessState::Suspicious, Some(target)) => face(&mut transform, target),
            _ => {
                if let Some(destination) = routine.destination {
                    walk_towards(&mut transform, destination, WALK_SPEED * dt);
                }
            }
        }
    }
}

fn walk_towards(transform: &mut Transform, target: Vec3, max_step: f32) {
    let to_target = (target - transform.translation).with_y(0.0);
    let distance = to_target.length();
    if distance <= ARRIVE_RADIUS {
        return;
    }
    let direction = to_target / distance;
    transform.translation += direction * max_step.min(distance);
    transform.look_to(direction, Vec3::Y);
}

fn face(transform: &mut Transform, target: Vec3) {
    let to_target = (target - transform.translation).with_y(0.0);
    if to_target.length_squared() > 1e-4 {
        transform.look_to(to_target, Vec3::Y);
    }
}

fn flee(transform: &mut Transform, threat: Vec3, dt: f32) {
    let away = (transform.translation - threat).with_y(0.0).normalize_or_zero();
    if away == Vec3::ZERO {
        return;
    }
    transform.translation += away * FLEE_SPEED * dt;
    transform.translation.x = transform.translation.x.clamp(-CAMPUS_HALF_EXTENT, CAMPUS_HALF_EXTENT);
    transform.translation.z = transform.translation.z.clamp(-CAMPUS_HALF_EXTENT, CAMPUS_HALF_EXTENT);
    transform.look_to(away, Vec3::Y);
}

/// Placeholder level points until a real level defines its own.
pub(super) fn demo_waypoints() -> Waypoints {
    let mut waypoints = Waypoints::default();
    for (key, x, z) in [
        ("gate", 0.0, 30.0),
        ("courtyard", 0.0, 12.0),
        ("classroom_a", -14.0, -12.0),
        ("classroom_b", 14.0, -12.0),
        ("cafeteria", -20.0, 14.0),
        ("library", 20.0, 14.0),
    ] {
        waypoints.insert(key, Vec3::new(x, NPC_HEIGHT, z));
    }
    waypoints
}

pub(super) fn spawn_demo_npcs(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waypoints: Res<Waypoints>,
) {
    use Activity::*;
    let at = TimeOfDay::hm;
    let demo = [
        (
            "NPC Azul",
            vec![
                (at(7, 0), "gate", Idle),
                (at(7, 5), "courtyard", Socialize),
                (at(7, 20), "classroom_a", Study),
                (at(12, 0), "cafeteria", Eat),
            ],
        ),
        (
            "NPC Verde",
            vec![
                (at(7, 0), "courtyard", Socialize),
                (at(7, 15), "library", Study),
                (at(7, 30), "classroom_b", Study),
            ],
        ),
        (
            "NPC Ámbar",
            vec![
                (at(7, 0), "cafeteria", Eat),
                (at(7, 10), "courtyard", Clean),
                (at(7, 25), "classroom_a", Study),
            ],
        ),
    ];

    let spawn_at = waypoints
        .get(&LocationKey::new("gate"))
        .unwrap_or(Vec3::new(0.0, NPC_HEIGHT, 30.0));
    let mesh = meshes.add(Capsule3d::new(0.3, 1.0));
    for (i, (name, entries)) in demo.into_iter().enumerate() {
        let entries = entries
            .into_iter()
            .map(|(start, location, activity)| ScheduleEntry::new(start, location, activity))
            .collect();
        let schedule = match Schedule::new(entries) {
            Ok(schedule) => schedule,
            Err(err) => {
                error!("{name}: {err}");
                continue;
            }
        };
        commands.spawn((
            Npc,
            NpcSchedule(schedule),
            Name::new(name),
            Mesh3d(mesh.clone()),
            // One material per NPC so it can be tinted by awareness state.
            MeshMaterial3d(materials.add(perception::CALM_COLOR)),
            Transform::from_translation(spawn_at + Vec3::X * (i as f32 * 1.5 - 1.5)),
        ));
    }
}
