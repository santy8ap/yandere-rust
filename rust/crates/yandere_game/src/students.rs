//! Students: spawned from `Students.json`, driven by
//! [`yandere_core::student_routine::StudentRoutine`].

use bevy::prelude::*;

use yandere_core::enums::ClubType;
use yandere_core::student_json::StudentJson;
use yandere_core::student_routine::{ActionContext, Destination, RoutineEvent, StudentRoutine};

use crate::clock::GameClock;
use crate::game_state::GameSet;
use crate::interaction::StudentInteractions;
use crate::layout::{SchoolLayout, StudentPlace};
use crate::player::Player;

/// `StudentScript.WalkSpeed`.
pub const WALK_SPEED: f32 = 1.0;
/// Pathfinding speed of a hurrying student.
pub const RUN_SPEED: f32 = 4.0;
/// Length of the shoe-change animation (scene asset; placeholder).
const SHOE_CHANGE_SECONDS: f32 = 3.0;
/// The first student ID that is a teacher (`StudentID > 89`).
const FIRST_TEACHER_ID: usize = 90;

#[derive(Resource)]
pub struct StudentData {
    pub students: Vec<StudentJson>,
    pub error: Option<String>,
}

impl StudentData {
    pub fn load() -> Self {
        match StudentJson::load_from_json(StudentJson::file_path()) {
            Ok(students) => Self {
                students,
                error: None,
            },
            Err(err) => Self {
                students: Vec::new(),
                error: Some(format!("{}: {err}", StudentJson::file_path().display())),
            },
        }
    }
}

#[derive(Component)]
pub struct Student {
    pub id: usize,
    pub place: StudentPlace,
    pub routine: StudentRoutine,
    pub target: Vec3,
    pub shoe_timer: Option<Timer>,
    /// If Some, the student is following the player and this is the player entity.
    pub following_player: Option<Entity>,
}

impl Student {
    fn retarget(&mut self, layout: &SchoolLayout) {
        if let Some(destination) = self.routine.destination() {
            self.target = layout.destination(self.place, destination);
        }
    }

    /// Called when the student starts following the player.
    pub fn start_following(&mut self, player_entity: Entity) {
        self.following_player = Some(player_entity);
    }

    /// Called when the student stops following the player and resumes routine.
    pub fn stop_following(&mut self, layout: &SchoolLayout) {
        self.following_player = None;
        self.retarget(layout);
    }
}

pub struct StudentsPlugin;

impl Plugin for StudentsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(StudentData::load())
            .init_resource::<SchoolLayout>()
            .add_systems(Startup, spawn_students)
            .add_systems(
                Update,
                (update_routines, move_students)
                    .chain()
                    .after(crate::interaction::tick_interactions)
                    .in_set(GameSet::World),
            );
    }
}

fn club_color(club: ClubType) -> Color {
    const PALETTE: [Color; 8] = [
        Color::srgb(0.95, 0.55, 0.65),
        Color::srgb(0.45, 0.65, 0.95),
        Color::srgb(0.55, 0.85, 0.55),
        Color::srgb(0.95, 0.80, 0.40),
        Color::srgb(0.75, 0.55, 0.95),
        Color::srgb(0.40, 0.85, 0.85),
        Color::srgb(0.95, 0.60, 0.35),
        Color::srgb(0.85, 0.85, 0.85),
    ];
    if club as i32 >= ClubType::Teacher as i32 {
        return Color::srgb(0.2, 0.2, 0.25);
    }
    PALETTE[(club as usize) % PALETTE.len()]
}

fn spawn_students(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    data: Res<StudentData>,
    layout: Res<SchoolLayout>,
) {
    let body = meshes.add(Capsule3d::new(0.25, 0.9));
    for (id, json) in data.students.iter().enumerate() {
        // Index 0 is unused and failed rows have no data (`Success`).
        if id == 0 || !json.success() || json.schedule_blocks().is_empty() {
            continue;
        }
        let place = StudentPlace {
            id,
            class: json.class(),
            seat: json.seat(),
            club: json.club(),
        };
        let ctx = ActionContext::new(json.persona(), json.club());
        let teacher = id >= FIRST_TEACHER_ID;
        let routine = StudentRoutine::new(json.schedule_blocks().to_vec(), &ctx, teacher);
        let start = match routine.destination() {
            Some(Destination::Nothing) | None => continue, // e.g. Info-chan
            Some(destination) if teacher => layout.destination(place, destination),
            Some(_) => layout.spawn_point(id),
        };
        let mut student = Student {
            id,
            place,
            routine,
            target: start,
            shoe_timer: None,
            following_player: None,
        };
        student.retarget(&layout);
        commands.spawn((
            Mesh3d(body.clone()),
            MeshMaterial3d(materials.add(club_color(json.club()))),
            Transform::from_translation(start + Vec3::Y * 0.7),
            student,
            Name::new(json.name().to_owned()),
        ));
    }
}

fn update_routines(
    time: Res<Time>,
    clock: Res<GameClock>,
    layout: Res<SchoolLayout>,
    interactions: Res<StudentInteractions>,
    player: Query<Entity, With<Player>>,
    mut students: Query<(&mut Student, &Transform)>,
) {
    let hour_time = clock.clock.hour_time();
    let player_entity = player.single().ok();

    for (mut student, transform) in &mut students {
        let student = &mut *student;

        // Check if this student has a FollowingPlayer interaction
        let is_following = interactions
            .0
            .get(student.id)
            .map(|i| i.ty == yandere_core::enums::StudentInteractionType::FollowingPlayer)
            .unwrap_or(false);

        if is_following && player_entity.is_some() {
            if let Some(player_entity) = player_entity {
                student.start_following(player_entity);
            }
        } else if student.following_player.is_some() {
            // Interaction ended, resume routine
            student.stop_following(&layout);
        }

        if let Some(timer) = &mut student.shoe_timer {
            if timer.tick(time.delta()).is_finished() {
                student.shoe_timer = None;
                if student.routine.finish_changing_shoes() == RoutineEvent::NewDestination {
                    student.retarget(&layout);
                }
            }
            continue;
        }
        // Finish an ongoing shoe change before following; do not freeze its timer.
        if student.following_player.is_some() {
            continue;
        }
        let here = Vec3::new(transform.translation.x, 0.0, transform.translation.z);
        let distance = here.distance(student.target);
        match student.routine.update(hour_time, distance, clock.day_over) {
            RoutineEvent::NewDestination => student.retarget(&layout),
            RoutineEvent::StartChangingShoes => {
                student.shoe_timer =
                    Some(Timer::from_seconds(SHOE_CHANGE_SECONDS, TimerMode::Once));
            }
            RoutineEvent::None => {}
        }
    }
}

fn move_students(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Student>)>,
    mut students: Query<(&Student, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let player_transform = player.single().ok();

    for (student, mut transform) in &mut students {
        if student.shoe_timer.is_some() {
            continue;
        }

        // If following player, move towards player
        if let Some(player_transform) = player_transform {
            if student.following_player.is_some() {
                let here = Vec3::new(transform.translation.x, 0.0, transform.translation.z);
                let target = Vec3::new(
                    player_transform.translation.x,
                    0.0,
                    player_transform.translation.z,
                );
                let to_target = target - here;
                let distance = to_target.length();

                // Keep a small distance behind the player
                const FOLLOW_DISTANCE: f32 = 2.0;
                if distance > FOLLOW_DISTANCE {
                    let direction = to_target / distance;
                    let step = direction * (WALK_SPEED * dt).min(distance - FOLLOW_DISTANCE);
                    transform.translation += step;
                    let look = Vec3::new(target.x, transform.translation.y, target.z);
                    if look.distance_squared(transform.translation) > 1e-4 {
                        transform.look_at(look, Vec3::Y);
                    }
                }
                continue;
            }
        }

        let here = Vec3::new(transform.translation.x, 0.0, transform.translation.z);
        let to_target = student.target - here;
        let distance = to_target.length();
        if distance < 0.05 {
            continue;
        }
        // Students who are far from where they should be hurry, like
        // `Hurry` students do in the original.
        let speed = if distance > 15.0 {
            RUN_SPEED
        } else {
            WALK_SPEED
        };
        let step = to_target / distance * (speed * dt).min(distance);
        transform.translation += step;
        let look = Vec3::new(student.target.x, transform.translation.y, student.target.z);
        if look.distance_squared(transform.translation) > 1e-4 {
            transform.look_at(look, Vec3::Y);
        }
    }
}

/// Human-readable description for the HUD.
pub fn describe(student: &Student) -> String {
    let routine = &student.routine;
    let block = routine.blocks().get(routine.phase());
    let state = if routine.changing_shoes() {
        "cambiándose los zapatos"
    } else if !routine.indoors() {
        "entrando al colegio"
    } else if routine.leaving() {
        "saliendo del colegio"
    } else {
        "en su horario"
    };
    let until = match block {
        Some(block) if block.time < 24.0 => {
            let minutes = (block.time * 60.0).round() as i32;
            format!(" hasta las {}:{:02}", minutes / 60, minutes % 60)
        }
        _ => String::new(),
    };
    let destination = routine
        .destination()
        .cloned()
        .unwrap_or(Destination::Nothing);
    let action = routine
        .action()
        .map(|action| format!("{action:?}"))
        .unwrap_or_default();
    format!(
        "Fase {} | {destination:?} / {action}{until} | {state}",
        routine.phase()
    )
}
