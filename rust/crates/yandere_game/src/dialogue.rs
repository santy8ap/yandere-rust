//! Playable conversation box.
//!
//! The menu flow lives in [`yandere_core::dialogue`]; this module feeds it
//! input, applies the social consequences and renders the box.  Open it with
//! `F` next to a student, move with the arrow keys and confirm with `Enter`.

use bevy::prelude::*;

use yandere_core::dialogue::{DialogueCommand, DialogueScreen, DialogueSession, persona_reply};
use yandere_core::enums::{PersonaType, StudentInteractionType};
use yandere_core::persona::persona_name;
use yandere_core::social::{SocialClass, SocialState, SocialStudent, SocialWorld};

use crate::about::AboutUi;
use crate::assets::GameAssets;
use crate::credits::CreditsUi;
use crate::game_state::YandereGameState;
use crate::interaction::StudentInteractions;
use crate::player::{Player, SelectedStudent, YandereState};
use crate::portraits::PortraitStore;
use crate::reputation::PlayerReputation;
use crate::students::{Student, StudentData};

/// How close the player must be to start a conversation.
const TALK_RANGE: f32 = 3.5;
const BOX_WIDTH: f32 = 760.0;
const PORTRAIT_SIZE: f32 = 132.0;

const PINK: Color = Color::srgb(1.0, 0.48, 0.68);
const TEXT: Color = Color::srgb(0.94, 0.94, 0.97);
const MUTED: Color = Color::srgb(0.58, 0.58, 0.64);
const WARNING: Color = Color::srgb(0.95, 0.82, 0.35);

const GREETING: &str = "Hey. What do you need?";
const COMPLIMENT_PROMPT: &str = "What do you want to compliment me on?";

/// Player-facing state of the dialogue box.
#[derive(Resource, Default)]
pub struct DialogueUi {
    session: Option<DialogueSession>,
    line: String,
    notice: String,
    compliment_used: bool,
}

impl DialogueUi {
    pub fn is_open(&self) -> bool {
        self.session.is_some()
    }

    fn close(&mut self) {
        self.session = None;
        self.line.clear();
        self.notice.clear();
        self.compliment_used = false;
    }
}

/// `SocialScript` state shared by every conversation.
#[derive(Resource, Default)]
pub struct SocialContacts(pub SocialState);

/// Dialogue input runs after the pause toggle and before movement.
/// The pause handler leaves `Esc` to an already open dialogue.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum DialogueSet {
    Input,
}

#[derive(Component)]
struct DialogueRoot;

#[derive(Component)]
struct DialoguePortrait;

#[derive(Component)]
struct DialogueText(DialogueTextKind);

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogueTextKind {
    Name,
    Line,
    Status,
    Hint,
    Option(usize),
}

pub struct DialoguePlugin;

impl Plugin for DialoguePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DialogueUi>()
            .init_resource::<SocialContacts>()
            .add_systems(Startup, (start_social, spawn_dialogue_ui))
            .add_systems(
                Update,
                (open_dialogue, handle_dialogue_input)
                    .chain()
                    .in_set(DialogueSet::Input),
            )
            .add_systems(Update, update_dialogue_ui.after(DialogueSet::Input));
    }
}

fn start_social(mut social: ResMut<SocialContacts>) {
    social.0.start();
}

fn spawn_dialogue_ui(mut commands: Commands) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                padding: UiRect::bottom(Val::Px(26.0)),
                ..default()
            },
            ZIndex(60),
            DialogueRoot,
            Name::new("Dialogue box"),
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Node {
                    width: Val::Px(BOX_WIDTH),
                    min_height: Val::Px(200.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(16.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::px(10.0, 10.0, 10.0, 10.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.045, 0.045, 0.07, 0.95)),
                BorderColor::all(PINK),
            ))
            .with_children(|panel| {
                panel.spawn((
                    ImageNode::default(),
                    Node {
                        width: Val::Px(PORTRAIT_SIZE),
                        height: Val::Px(PORTRAIT_SIZE),
                        ..default()
                    },
                    DialoguePortrait,
                ));

                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        row_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|column| {
                        column.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(24.0),
                                ..default()
                            },
                            TextColor(PINK),
                            DialogueText(DialogueTextKind::Name),
                        ));
                        column.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(TEXT),
                            DialogueText(DialogueTextKind::Line),
                        ));
                        column.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(WARNING),
                            DialogueText(DialogueTextKind::Status),
                        ));
                        for index in 0..3 {
                            column.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(19.0),
                                    ..default()
                                },
                                TextColor(TEXT),
                                DialogueText(DialogueTextKind::Option(index)),
                            ));
                        }
                        column.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(MUTED),
                            DialogueText(DialogueTextKind::Hint),
                        ));
                    });
            });
    });
}

fn open_dialogue(
    game: Res<YandereGameState>,
    keys: Res<ButtonInput<KeyCode>>,
    about: Res<AboutUi>,
    credits: Res<CreditsUi>,
    data: Res<StudentData>,
    social: Res<SocialContacts>,
    students: Query<(&Student, &Transform)>,
    player: Query<&Transform, (With<Player>, Without<Student>)>,
    mut selected: ResMut<SelectedStudent>,
    mut ui: ResMut<DialogueUi>,
) {
    if !game.is_playing()
        || ui.is_open()
        || about.visible
        || credits.visible
        || !keys.just_pressed(KeyCode::KeyF)
    {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    let Some((student, _)) = students
        .iter()
        .map(|(student, transform)| (student, transform.translation.distance(player.translation)))
        .filter(|(_, distance)| *distance < TALK_RANGE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
    else {
        return;
    };
    let Some(json) = data.students.get(student.id) else {
        return;
    };
    if !json.success() {
        return;
    }

    ui.session = Some(DialogueSession::new(student.id, json.persona()));
    ui.line = GREETING.to_owned();
    ui.notice.clear();
    ui.compliment_used = social
        .0
        .complimented
        .get(student.id)
        .copied()
        .unwrap_or(false);
    // Hide the inspection panel while the box has its own portrait.
    selected.0 = None;
}

fn handle_dialogue_input(
    keys: Res<ButtonInput<KeyCode>>,
    data: Res<StudentData>,
    mut social: ResMut<SocialContacts>,
    mut reputation: ResMut<PlayerReputation>,
    mut interactions: ResMut<StudentInteractions>,
    mut yandere_state: ResMut<YandereState>,
    mut ui: ResMut<DialogueUi>,
) {
    if !ui.is_open() {
        return;
    }

    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace) {
        let close = ui.session.as_mut().map_or(true, |session| session.back());
        if close {
            social.0.save_friendships();
            ui.close();
        } else {
            ui.line = GREETING.to_owned();
            ui.notice.clear();
        }
        return;
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        if let Some(session) = ui.session.as_mut() {
            session.tap_up();
        }
        ui.notice.clear();
        return;
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        if let Some(session) = ui.session.as_mut() {
            session.tap_down();
        }
        ui.notice.clear();
        return;
    }

    if !(keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space)) {
        return;
    }
    let student_id = ui.session.as_ref().map_or(0, |session| session.student_id);
    let Some(command) = ui.session.as_mut().and_then(DialogueSession::confirm) else {
        return;
    };

    match command {
        DialogueCommand::OpenCompliment => {
            if ui.compliment_used {
                ui.notice = "Ya elogiaste a este estudiante hoy.".to_owned();
                return;
            }
            if let Some(session) = ui.session.as_mut() {
                session.open_compliment();
            }
            ui.line = COMPLIMENT_PROMPT.to_owned();
            ui.notice.clear();
        }
        DialogueCommand::Compliment(persona) => {
            let Some(json) = data.students.get(student_id) else {
                ui.close();
                return;
            };
            let student = SocialStudent {
                student_id,
                club: json.club(),
                persona: json.persona(),
                traumatized: false,
                male: json.gender() == 1,
                friend: false,
                new_friend: false,
                chameleon: false,
            };
            let tick = social.0.compliment(
                &student,
                &SocialClass::default(),
                &SocialWorld::default(),
                persona as usize,
            );

            ui.line = if let Some(dialogue) = tick.dialogue {
                dialogue.to_owned()
            } else if tick.persona_dialogue {
                persona_reply(json.persona()).to_owned()
            } else if ui.compliment_used {
                "I already complimented you today.".to_owned()
            } else {
                "...".to_owned()
            };
            ui.compliment_used = true;
            if tick.reputation_gain != 0.0 {
                reputation.0.apply(tick.reputation_gain);
            }
            social.0.save_friendships();
            if let Some(session) = ui.session.as_mut() {
                session.show_main();
            }
            ui.notice.clear();
        }
        DialogueCommand::AskFavor => {
            if interactions
                .0
                .get(student_id)
                .is_some_and(|i| i.ty == StudentInteractionType::FollowingPlayer)
            {
                interactions.end(student_id);
                yandere_state.0.dismiss_follower(student_id);
                ui.line = "Volveré a mi rutina.".to_owned();
            } else {
                interactions.start(student_id, StudentInteractionType::FollowingPlayer, 60.0);
                yandere_state.0.ask_follow(student_id);
                ui.line = "Te seguiré durante un minuto. Vuelve a pedirme un favor para terminar."
                    .to_owned();
            }
            ui.notice.clear();
            if let Some(session) = ui.session.as_mut() {
                session.show_main();
            }
        }
        DialogueCommand::Goodbye => {
            social.0.save_friendships();
            ui.close();
        }
    }
}

fn update_dialogue_ui(
    ui: Res<DialogueUi>,
    data: Res<StudentData>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut portraits: ResMut<PortraitStore>,
    mut root: Query<&mut Node, With<DialogueRoot>>,
    mut texts: Query<(&DialogueText, &mut Text, &mut TextColor)>,
    mut portrait: Query<&mut ImageNode, With<DialoguePortrait>>,
) {
    if !ui.is_changed() {
        return;
    }
    let Ok(mut root) = root.single_mut() else {
        return;
    };
    let Some(session) = &ui.session else {
        root.display = Display::None;
        return;
    };
    root.display = Display::Flex;

    let json = data.students.get(session.student_id);
    let name = json.map_or("???", |json| json.name());
    let persona = json.map_or(PersonaType::None, |json| json.persona());
    let labels = session.option_labels();
    let compliment_used = ui.compliment_used;

    for (marker, mut text, mut color) in &mut texts {
        match marker.0 {
            DialogueTextKind::Name => {
                text.0 = format!("{name}  ·  {}", persona_name(persona));
                color.0 = PINK;
            }
            DialogueTextKind::Line => {
                text.0 = if ui.line.is_empty() {
                    String::new()
                } else {
                    format!("\"{}\"", ui.line)
                };
                color.0 = TEXT;
            }
            DialogueTextKind::Status => {
                text.0 = ui.notice.clone();
                color.0 = WARNING;
            }
            DialogueTextKind::Hint => {
                text.0 = match session.screen {
                    DialogueScreen::Main => {
                        "↑/↓: elegir · Enter: confirmar · Esc: salir".to_owned()
                    }
                    DialogueScreen::Compliment => {
                        "↑/↓: elegir · Enter: elogiar · Esc: volver".to_owned()
                    }
                };
                color.0 = MUTED;
            }
            DialogueTextKind::Option(index) => {
                let label = labels.get(index).copied().unwrap_or("");
                let disabled =
                    session.screen == DialogueScreen::Main && index == 0 && compliment_used;
                let selected = index == session.selected;
                let prefix = if selected { "▶ " } else { "  " };
                text.0 = if disabled {
                    format!("{prefix}{label}  ·  ya usado")
                } else {
                    format!("{prefix}{label}")
                };
                color.0 = if disabled {
                    MUTED
                } else if selected {
                    PINK
                } else {
                    TEXT
                };
            }
        }
    }

    if let Some(handle) = portraits.handle(&assets, &mut images, session.student_id) {
        if let Ok(mut portrait) = portrait.single_mut() {
            portrait.image = handle;
        }
    }
}

#[cfg(test)]
mod runtime_tests {
    use super::*;
    use yandere_core::{
        enums::ClubType,
        student_json::StudentJson,
        student_routine::{ActionContext, StudentRoutine},
    };

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    }

    fn scene() -> (App, Entity) {
        let mut app = crate::headless_app();
        let mut value = serde_json::to_value(StudentJson::default()).unwrap();
        value["success"] = true.into();
        let json: StudentJson = serde_json::from_value(value).unwrap();
        app.world_mut().resource_mut::<StudentData>().students = vec![StudentJson::default(), json];
        let ctx = ActionContext::new(PersonaType::Heroic, ClubType::None);
        let student = app
            .world_mut()
            .spawn((
                Student {
                    id: 1,
                    place: crate::layout::StudentPlace {
                        id: 1,
                        class: 11,
                        seat: 1,
                        club: ClubType::None,
                    },
                    routine: StudentRoutine::new(vec![], &ctx, false),
                    target: Vec3::ZERO,
                    shoe_timer: None,
                    following_player: None,
                },
                Transform::from_xyz(0.0, 0.8, 21.0),
            ))
            .id();
        (app, student)
    }

    #[test]
    fn dialogue_freezes_movement_and_following_can_be_cancelled() {
        let (mut app, student) = scene();
        press(&mut app, KeyCode::KeyF);
        assert!(app.world().resource::<DialogueUi>().is_open());
        let initial = app.world().get::<Transform>(student).unwrap().translation;
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.world().resource::<YandereState>().0.followers, vec![1]);
        assert_eq!(
            app.world().get::<Transform>(student).unwrap().translation,
            initial
        );
        press(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<YandereGameState>().is_playing());
        assert!(
            app.world()
                .get::<Student>(student)
                .unwrap()
                .following_player
                .is_some()
        );
        assert!(app.world().get::<Transform>(student).unwrap().translation.z > initial.z);
        press(&mut app, KeyCode::KeyF);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Escape);
        assert!(
            app.world()
                .resource::<YandereState>()
                .0
                .followers
                .is_empty()
        );
        assert!(
            app.world()
                .get::<Student>(student)
                .unwrap()
                .following_player
                .is_none()
        );
    }

    #[test]
    fn expired_following_clears_player_and_student_on_same_frame() {
        let (mut app, student) = scene();
        app.world_mut()
            .resource_mut::<StudentInteractions>()
            .0
            .start(1, StudentInteractionType::FollowingPlayer, 0.15);
        app.world_mut()
            .resource_mut::<YandereState>()
            .0
            .ask_follow(1);
        app.update();
        assert!(
            app.world()
                .get::<Student>(student)
                .unwrap()
                .following_player
                .is_some()
        );
        app.update();
        assert!(
            app.world()
                .resource::<YandereState>()
                .0
                .followers
                .is_empty()
        );
        assert!(
            app.world()
                .get::<Student>(student)
                .unwrap()
                .following_player
                .is_none()
        );
    }

    #[test]
    fn paused_game_does_not_open_dialogue_or_accelerate_time() {
        let (mut app, _) = scene();
        press(&mut app, KeyCode::KeyT);
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            10.0
        );
        press(&mut app, KeyCode::Escape);
        press(&mut app, KeyCode::KeyF);
        assert!(!app.world().resource::<DialogueUi>().is_open());
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
    }
}
