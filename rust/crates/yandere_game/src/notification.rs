//! Integration of `yandere_core::notification::NotificationSystem` with Bevy.
//!
//! Shows on-screen notifications when students witness the player, blood is
//! found, reputation drops, etc.

use bevy::prelude::*;

use yandere_core::enums::NotificationType;
use yandere_core::notification::NotificationSystem;

#[derive(Resource, Default)]
pub struct GameNotifications(pub NotificationSystem);

pub struct NotificationPlugin;

impl Plugin for NotificationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameNotifications::new())
            .add_systems(Update, update_notification_hud);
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
    mut text: Query<&mut Text, With<crate::hud::HudText>>,
) {
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    let active: Vec<_> = notifications.0.active().collect();
    if active.is_empty() {
        return;
    }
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
