//! Bevy presentation of `AboutScript.cs`.
//!
//! The animation state machine is ported faithfully in
//! [`yandere_core::about`]; this module only maps its label positions and
//! alpha values to Bevy UI nodes.  Press `F1` to open the About screen and
//! `Space` / `Enter` to advance it, mirroring `Xbox_A` in the original.

use crate::dialogue::DialogueSet;
use crate::game_state::GameSet;
use bevy::prelude::*;

use yandere_core::about::AboutScreen;

/// Number of `Labels` entries in the original scene.
const NUM_LABELS: usize = 5;

/// Placeholder label texts.  The real strings live in the Unity scene, not in
/// `AboutScript.cs`, so the port uses descriptive labels until the scene
/// assets are extracted.
const LABEL_TEXTS: [&str; NUM_LABELS] = [
    "Yandere Simulator",
    "Rust port",
    "Assembly-CSharp",
    "Bevy + Linux",
    "AboutScript",
];

/// Horizontal pixel position of `localPosition.x == 0`.
const LABEL_CENTER_X: f32 = 640.0;
/// Pixels per Unity unit for the label slide.
const LABEL_SCALE: f32 = 0.25;
const LABEL_BASE_FONT: f32 = 34.0;
const YUNO2_BASE_FONT: f32 = 32.0;

#[derive(Resource)]
pub struct AboutUi {
    pub screen: AboutScreen,
    pub visible: bool,
}

impl Default for AboutUi {
    fn default() -> Self {
        let mut screen = AboutScreen::new(NUM_LABELS);
        screen.start();
        Self {
            screen,
            visible: false,
        }
    }
}

#[derive(Component)]
struct AboutRoot;

#[derive(Component)]
struct AboutLabelUi(usize);

#[derive(Component)]
struct AboutLinkText;

#[derive(Component)]
struct AboutYuno1Text;

#[derive(Component)]
struct AboutYuno2Text;

pub struct AboutPlugin;

impl Plugin for AboutPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AboutUi>()
            .add_systems(Startup, spawn_about_ui)
            .add_systems(
                Update,
                (toggle_about, advance_about, update_about_ui)
                    .chain()
                    .after(GameSet::Input)
                    .before(DialogueSet::Input),
            );
    }
}

fn spawn_about_ui(mut commands: Commands) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.88)),
            ZIndex(1000),
            AboutRoot,
            Name::new("About screen"),
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        for (index, text) in LABEL_TEXTS.iter().enumerate() {
            parent.spawn((
                Text::new(*text),
                TextFont {
                    font_size: FontSize::Px(LABEL_BASE_FONT),
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(LABEL_CENTER_X + 2000.0 * LABEL_SCALE),
                    top: Val::Px(150.0 + index as f32 * 60.0),
                    ..default()
                },
                AboutLabelUi(index),
            ));
        }

        parent.spawn((
            Text::new("Espacio / Enter: avanzar   ·   Esc o F1: cerrar"),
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

        parent.spawn((
            Text::new("Yandere Simulator — Rust port"),
            TextFont {
                font_size: FontSize::Px(26.0),
                ..default()
            },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(100.0),
                left: Val::Px(28.0),
                ..default()
            },
            AboutLinkText,
        ));

        parent.spawn((
            Text::new("Yuno 1"),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(100.0),
                left: Val::Px(420.0),
                ..default()
            },
            AboutYuno1Text,
        ));

        parent.spawn((
            Text::new("Yuno 2"),
            TextFont {
                font_size: FontSize::Px(0.0),
                ..default()
            },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(100.0),
                left: Val::Px(540.0),
                ..default()
            },
            AboutYuno2Text,
        ));
    });
}

fn toggle_about(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<AboutUi>,
    mut root: Query<&mut Node, With<AboutRoot>>,
) {
    let open = keys.just_pressed(KeyCode::F1);
    let close = keys.just_pressed(KeyCode::Escape);
    if !open && !(close && ui.visible) {
        return;
    }

    ui.visible = if open { !ui.visible } else { false };
    if ui.visible {
        ui.screen.start();
    }
    if let Ok(mut node) = root.single_mut() {
        node.display = if ui.visible {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn advance_about(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<AboutUi>) {
    if ui.visible && (keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter)) {
        ui.screen.press_a();
    }
}

fn update_about_ui(
    time: Res<Time>,
    mut ui: ResMut<AboutUi>,
    mut labels: Query<(&AboutLabelUi, &mut Node, &mut TextColor)>,
    mut link: Query<&mut TextColor, (With<AboutLinkText>, Without<AboutLabelUi>)>,
    mut yuno1: Query<
        &mut TextColor,
        (
            With<AboutYuno1Text>,
            Without<AboutLabelUi>,
            Without<AboutLinkText>,
        ),
    >,
    mut yuno2: Query<
        (&mut TextColor, &mut TextFont),
        (
            With<AboutYuno2Text>,
            Without<AboutLabelUi>,
            Without<AboutLinkText>,
            Without<AboutYuno1Text>,
        ),
    >,
) {
    if !ui.visible {
        return;
    }
    ui.screen.update(time.delta_secs());

    for (marker, mut node, mut color) in &mut labels {
        if let Some(label) = ui.screen.labels.get(marker.0) {
            node.left = Val::Px(LABEL_CENTER_X + label.local_position.x * LABEL_SCALE);
            color.0 = Color::WHITE;
        }
    }

    if let Ok(mut color) = link.single_mut() {
        color.0 = Color::srgba(1.0, 1.0, 1.0, ui.screen.link_label_alpha.clamp(0.0, 1.0));
    }
    if let Ok(mut color) = yuno1.single_mut() {
        color.0 = Color::srgba(1.0, 1.0, 1.0, ui.screen.yuno1_alpha.clamp(0.0, 1.0));
    }
    if let Ok((mut color, mut font)) = yuno2.single_mut() {
        color.0 = Color::srgba(1.0, 1.0, 1.0, ui.screen.yuno2_alpha.clamp(0.0, 1.0));
        font.font_size = FontSize::Px(YUNO2_BASE_FONT * ui.screen.yuno2_scale.x.max(0.0));
    }
}
