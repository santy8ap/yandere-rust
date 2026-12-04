//! Player movement, camera follow and student inspection.

use bevy::prelude::*;

use yandere_core::yandere_script::YandereScript;

use crate::dialogue::{DialogueSet, DialogueUi};
use crate::game_state::GameSet;
use crate::students::Student;

const PLAYER_SPEED: f32 = 4.0;
const SPRINT_MULTIPLIER: f32 = 1.8;
const CAMPUS_HALF_EXTENT: f32 = 40.0;
const INSPECT_RANGE: f32 = 3.0;
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 14.0, 16.0);

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct CameraRig;

/// The student entity currently shown in the HUD.
#[derive(Resource, Default)]
pub struct SelectedStudent(pub Option<Entity>);

/// Player state (sanity, inventory, followers, etc.) ported from YandereScript.
#[derive(Resource, Default)]
pub struct YandereState(pub YandereScript);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedStudent>()
            .init_resource::<YandereState>()
            .add_systems(Startup, spawn_player)
            .add_systems(
                Update,
                (move_player, follow_player, inspect_student)
                    .chain()
                    .after(DialogueSet::Input)
                    .in_set(GameSet::World),
            );
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::new(0.3, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.15, 0.2))),
        Transform::from_xyz(0.0, 0.8, 24.0),
        Player,
        Name::new("Ayano"),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 0.8, 24.0) + CAMERA_OFFSET)
            .looking_at(Vec3::new(0.0, 0.0, 24.0), Vec3::Y),
        CameraRig,
    ));
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    dialogue: Res<DialogueUi>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    if dialogue.is_open() {
        return;
    }
    let Ok(mut transform) = query.single_mut() else {
        return;
    };
    let mut direction = Vec3::ZERO;
    for (key, step) in [
        (KeyCode::KeyW, Vec3::NEG_Z),
        (KeyCode::KeyS, Vec3::Z),
        (KeyCode::KeyA, Vec3::NEG_X),
        (KeyCode::KeyD, Vec3::X),
    ] {
        if keys.pressed(key) {
            direction += step;
        }
    }
    if direction == Vec3::ZERO {
        return;
    }
    let sprinting = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let speed = PLAYER_SPEED * if sprinting { SPRINT_MULTIPLIER } else { 1.0 };
    // Real time: the player is not sped up by the time skip.
    transform.translation += direction.normalize() * speed * time.delta_secs();
    transform.translation.x = transform
        .translation
        .x
        .clamp(-CAMPUS_HALF_EXTENT, CAMPUS_HALF_EXTENT);
    transform.translation.z = transform
        .translation
        .z
        .clamp(-CAMPUS_HALF_EXTENT, CAMPUS_HALF_EXTENT);
    transform.look_to(direction.normalize(), Vec3::Y);
}

fn follow_player(
    player: Query<&Transform, (With<Player>, Without<CameraRig>)>,
    mut camera: Query<&mut Transform, With<CameraRig>>,
    time: Res<Time<Real>>,
) {
    let (Ok(player), Ok(mut camera)) = (player.single(), camera.single_mut()) else {
        return;
    };
    let target = player.translation;
    // Frame-rate independent smoothing.
    let t = 1.0 - (-5.0 * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(target + CAMERA_OFFSET, t);
    camera.look_at(target, Vec3::Y);
}

fn inspect_student(
    keys: Res<ButtonInput<KeyCode>>,
    dialogue: Res<DialogueUi>,
    player: Query<&Transform, With<Player>>,
    students: Query<(Entity, &Transform), With<Student>>,
    mut selected: ResMut<SelectedStudent>,
) {
    if dialogue.is_open() || !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    selected.0 = students
        .iter()
        .map(|(entity, transform)| (entity, transform.translation.distance(player.translation)))
        .filter(|(_, distance)| *distance < INSPECT_RANGE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity);
}
