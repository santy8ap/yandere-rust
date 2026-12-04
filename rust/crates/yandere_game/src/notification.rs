//! Integration of `yandere_core::notification::NotificationSystem` with Bevy.
//!
//! Shows on-screen notifications when students witness the player, blood is
//! found, reputation drops, etc.

use bevy::prelude::*;

use yandere_core::enums::NotificationType;
use yandere_core::notification::NotificationSystem;

use crate::game_state::GameSet;

#[derive(Resource, Default)]
pub struct GameNotifications(pub NotificationSystem);

#[derive(Component)]
struct NotificationText;

pub struct NotificationPlugin;

impl Plugin for NotificationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameNotifications::new())
            .add_systems(Startup, spawn_notification_hud)
            .add_systems(Update, update_notification_hud.in_set(GameSet::World));
    }
}

impl GameNotifications {
    pub fn new() -> Self {
        Self(NotificationSystem::new(50))
    }

    pub fn notify(&mut self, ty: NotificationType, message: impl Into<String>) {
        self.0.notify(ty, message);
    }
}

fn update_notification_hud(
    notifications: Res<GameNotifications>,
    mut text: Query<&mut Text, With<NotificationText>>,
) {
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    let active: Vec<_> = notifications.0.active().collect();
    let mut lines: Vec<String> = active
        .iter()
        .map(|n| format!("[{:?}] {}", n.ty, n.message))
        .collect();
    lines.truncate(5);
    let text_str = lines.join("\n");
    if text.0 != text_str {
        text.0 = text_str;
    }
}

fn spawn_notification_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            bottom: Val::Px(55.0),
            max_width: Val::Px(450.0),
            ..default()
        },
        NotificationText,
    ));
}
