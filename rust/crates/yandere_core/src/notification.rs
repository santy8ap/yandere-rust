//! Port of the in-game notification system (`NotificationType`).
//!
//! The original shows on-screen notifications when the player is noticed,
//! a corpse is found, blood is seen, etc.  This port keeps the notification
//! records and a small ring buffer; rendering stays in the Bevy layer.

use serde::{Deserialize, Serialize};

use crate::enums::NotificationType;

/// A single notification shown on screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notification {
    pub ty: NotificationType,
    /// Human-readable message (localised in the original).
    pub message: String,
    /// Whether the notification is still active.
    pub active: bool,
}

impl Notification {
    pub fn new(ty: NotificationType, message: impl Into<String>) -> Self {
        Self {
            ty,
            message: message.into(),
            active: true,
        }
    }

    pub fn dismiss(&mut self) {
        self.active = false;
    }
}

/// A fixed-capacity ring buffer of recent notifications.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NotificationSystem {
    notifications: Vec<Notification>,
    max_count: usize,
}

impl NotificationSystem {
    pub fn new(max_count: usize) -> Self {
        Self {
            notifications: Vec::new(),
            max_count,
        }
    }

    /// Add a notification, dropping the oldest if the buffer is full.
    pub fn push(&mut self, notification: Notification) {
        if self.max_count == 0 {
            return;
        }
        if self.notifications.len() >= self.max_count {
            self.notifications.remove(0);
        }
        self.notifications.push(notification);
    }

    /// Push a convenience notification.
    pub fn notify(&mut self, ty: NotificationType, message: impl Into<String>) {
        self.push(Notification::new(ty, message));
    }

    /// Iterate over active notifications.
    pub fn active(&self) -> impl Iterator<Item = &Notification> {
        self.notifications.iter().filter(|n| n.active)
    }

    /// Dismiss all notifications of a given type.
    pub fn dismiss_type(&mut self, ty: NotificationType) {
        for n in &mut self.notifications {
            if n.ty == ty {
                n.dismiss();
            }
        }
    }

    /// Dismiss all notifications.
    pub fn dismiss_all(&mut self) {
        for n in &mut self.notifications {
            n.dismiss();
        }
    }

    pub fn count(&self) -> usize {
        self.notifications.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_drops_oldest() {
        let mut sys = NotificationSystem::new(3);
        sys.notify(NotificationType::Info, "a");
        sys.notify(NotificationType::Info, "b");
        sys.notify(NotificationType::Info, "c");
        sys.notify(NotificationType::Info, "d");

        assert_eq!(sys.count(), 3);
        let active: Vec<_> = sys.active().collect();
        assert_eq!(active.len(), 3);
        assert_eq!(active[0].message, "b");
    }

    #[test]
    fn dismiss_type() {
        let mut sys = NotificationSystem::new(10);
        sys.notify(NotificationType::Bloody, "blood");
        sys.notify(NotificationType::Body, "body");
        sys.dismiss_type(NotificationType::Bloody);

        let active: Vec<_> = sys.active().collect();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].ty, NotificationType::Body);
    }
}
