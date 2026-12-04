//! Bevy presentation of `CreditsScript.cs`.
//!
//! The timing, spawning and fade-out live in [`yandere_core::credits`]; this
//! module renders the spawned names as a scrolling list.  Press `F2` to open
//! the credits and `Space` / `Enter` to skip them (the original's `Xbox_X`).

use crate::dialogue::DialogueSet;
use crate::game_state::GameSet;
use bevy::prelude::*;

use yandere_core::credit_json::CreditJson;
use yandere_core::credits::CreditsState;

/// Placeholder song length; the original reads `Jukebox.clip.length`.
const MUSIC_LENGTH: f32 = 60.0;
/// Keep the last few names on screen so the list does not grow forever.
const MAX_VISIBLE_CREDITS: usize = 14;

#[derive(Resource)]
pub struct CreditsUi {
    pub state: CreditsState,
    pub credits: Vec<CreditJson>,
    pub spawned: Vec<usize>,
    pub visible: bool,
}

impl Default for CreditsUi {
    fn default() -> Self {
        let credits = CreditJson::load_from_json(CreditJson::file_path()).unwrap_or_default();
        let state = CreditsState::from_globals(credits.len(), MUSIC_LENGTH);
        Self {
            state,
            credits,
            spawned: Vec::new(),
            visible: false,
        }
    }
}

#[derive(Component)]
struct CreditsRoot;

#[derive(Component)]
struct CreditsBody;

pub struct CreditsPlugin;

impl Plugin for CreditsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CreditsUi>()
            .add_systems(Startup, spawn_credits_ui)
            .add_systems(
                Update,
                (toggle_credits, update_credits)
                    .chain()
                    .after(GameSet::Input)
                    .before(DialogueSet::Input),
            );
    }
}

fn spawn_credits_ui(mut commands: Commands) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.0, 0.0, 0.0)),
            ZIndex(1001),
            CreditsRoot,
            Name::new("Credits screen"),
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Text::new("CREDITS"),
            TextFont {
                font_size: FontSize::Px(40.0),
                ..default()
            },
            TextColor(Color::WHITE),
            Node {
                margin: UiRect::top(Val::Px(40.0)),
                align_self: AlignSelf::Center,
                ..default()
            },
        ));

        parent.spawn((
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9)),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(110.0),
                left: Val::Px(80.0),
                width: Val::Percent(80.0),
                ..default()
            },
            CreditsBody,
        ));

        parent.spawn((
            Text::new("Espacio / Enter: saltar   ·   Esc o F2: cerrar"),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::srgba(0.8, 0.8, 0.8, 0.8)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(28.0),
                left: Val::Px(28.0),
                ..default()
            },
        ));
    });
}

fn toggle_credits(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<CreditsUi>,
    mut root: Query<&mut Node, With<CreditsRoot>>,
) {
    let open = keys.just_pressed(KeyCode::F2);
    let close = keys.just_pressed(KeyCode::Escape);
    if !open && !(close && ui.visible) {
        return;
    }

    ui.visible = if open { !ui.visible } else { false };
    if ui.visible {
        ui.state = CreditsState::from_globals(ui.credits.len(), MUSIC_LENGTH);
        ui.spawned.clear();
    }

    if let Ok(mut node) = root.single_mut() {
        node.display = if ui.visible {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn update_credits(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<CreditsUi>,
    mut body: Query<&mut Text, With<CreditsBody>>,
    mut root: Query<&mut Node, With<CreditsRoot>>,
) {
    if !ui.visible {
        return;
    }

    let tick = {
        let CreditsUi { state, credits, .. } = &mut *ui;
        state.update(
            credits,
            time.delta_secs(),
            keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter),
            false,
            false,
        )
    };

    if let Some(index) = tick.spawned {
        ui.spawned.push(index);
        if ui.spawned.len() > MAX_VISIBLE_CREDITS {
            ui.spawned.remove(0);
        }
    }

    let lines: Vec<String> = ui
        .spawned
        .iter()
        .filter_map(|index| ui.credits.get(*index))
        .map(|credit| {
            let name = credit.name();
            if name.trim().is_empty() {
                String::new()
            } else if credit.size() >= 2 {
                format!("★ {name}")
            } else {
                name.to_owned()
            }
        })
        .collect();

    if let Ok(mut text) = body.single_mut() {
        text.0 = lines.join("\n");
    }

    if tick.fade_complete {
        ui.visible = false;
        if let Ok(mut node) = root.single_mut() {
            node.display = Display::None;
        }
    }
}
