//! Native Linux front-end for the Yandere Simulator Rust port.
//!
//! The simulation lives in `yandere_core` (clock, schedules, data, save
//! keys); this crate only renders it with Bevy and feeds it input.  Unity
//! assets (models, animations, the school scene) are not ported yet, so the
//! school is a placeholder layout made of primitives.

mod about;
mod clock;
mod credits;
mod game_state;
mod hud;
mod interaction;
mod layout;
mod notification;
mod npc_ai;
mod player;
mod reputation;
mod students;
mod witness;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use about::AboutPlugin;
use clock::{ClockPlugin, Sun};
use credits::CreditsPlugin;
use game_state::GameStatePlugin;
use hud::HudPlugin;
use interaction::InteractionPlugin;
use layout::SchoolLayout;
use notification::NotificationPlugin;
use npc_ai::NpcAiPlugin;
use player::PlayerPlugin;
use reputation::ReputationPlugin;
use students::StudentsPlugin;
use witness::WitnessPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Yandere Simulator — Rust Port".to_owned(),
                resolution: WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.72, 0.90)))
        .add_plugins((
            ClockPlugin,
            GameStatePlugin,
            AboutPlugin,
            CreditsPlugin,
            StudentsPlugin,
            PlayerPlugin,
            HudPlugin,
            InteractionPlugin,
            NotificationPlugin,
            WitnessPlugin,
            NpcAiPlugin,
            ReputationPlugin,
        ))
        .add_systems(Startup, setup_world)
        .run();
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    layout: Res<SchoolLayout>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(90.0, 0.2, 90.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.32, 0.55, 0.30))),
        Transform::from_xyz(0.0, -0.1, 0.0),
        Name::new("Ground"),
    ));
    for area in layout.areas() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(area.size.x, 0.05, area.size.y))),
            MeshMaterial3d(materials.add(area.color)),
            Transform::from_translation(area.center + Vec3::Y * 0.025),
            Name::new(area.name),
        ));
    }
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.5, 0.0)),
        Sun,
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.75, 0.75, 0.75),
        brightness: 300.0,
        ..default()
    });
}
