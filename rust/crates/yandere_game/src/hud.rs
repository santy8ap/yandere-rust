//! On-screen labels: `ClockScript`'s time / period / day labels and the
//! inspected student.

use bevy::prelude::*;

use yandere_core::club::club_name;
use yandere_core::persona::persona_name;

use crate::clock::GameClock;
use crate::player::SelectedStudent;
use crate::students::{self, Student, StudentData};

#[derive(Component)]
pub struct HudText;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, update_hud);
    }
}

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
        HudText,
    ));
    commands.spawn((
        Text::new(
            "WASD: mover | Shift: correr | E: inspeccionar | F: hablar | T (mantener): saltar tiempo | F1: about | F2: créditos",
        ),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}

fn update_hud(
    game: Res<GameClock>,
    state: Res<crate::game_state::YandereGameState>,
    data: Res<StudentData>,
    selected: Res<SelectedStudent>,
    students: Query<&Student>,
    mut text: Query<&mut Text, With<HudText>>,
) {
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    let clock = &game.clock;
    let period = clock.period().map(|p| p.label()).unwrap_or("");
    let mut hud = format!(
        "{} | {} | {}\nEstudiantes: {}",
        game.day_label(),
        clock.time_text(),
        period,
        students.iter().count()
    );
    if state.is_paused() {
        hud.push_str("\nPAUSA · Esc para continuar");
    }
    if game.day_over {
        hud.push_str("\n\nFIN DEL DÍA (6:00 PM)");
    }
    if let Some(error) = &data.error {
        hud.push_str(&format!("\nError de datos: {error}"));
    }
    if let Some(student) = selected.0.and_then(|entity| students.get(entity).ok()) {
        if let Some(json) = data.students.get(student.id) {
            hud.push_str(&format!(
                "\n\n#{} {} (clase {}, asiento {})\nClub: {} | Persona: {}\n{}\n{}",
                student.id,
                json.name(),
                json.class(),
                json.seat(),
                club_name(json.club()).unwrap_or("Teacher"),
                persona_name(json.persona()),
                students::describe(student),
                json.info()
            ));
        }
    }
    **text = hud;
}
