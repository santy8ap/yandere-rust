use serde::{Deserialize, Serialize};

// Ported from EventManagerScript (Assembly-CSharp.dll, token 0x02000312)
// 32 fields, 5 methods. Evidence: ev_fbdfb0999197d2df11ba54eeea0f04e9ef4dce55ea5ffa0b83f27b5a08b098f9
// Scripted event management: scheduling and triggering in-game events.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventManagerScript {
    pub active: bool,
    pub current_event: i32,
    pub event_index: usize,
    pub events_scheduled: Vec<i32>,
    pub events_completed: Vec<bool>,
    pub event_timer: f32,
    pub event_delay: f32,
}

impl Default for EventManagerScript {
    fn default() -> Self {
        Self {
            active: false,
            current_event: 0,
            event_index: 0,
            events_scheduled: Vec::new(),
            events_completed: Vec::new(),
            event_timer: 0.0,
            event_delay: 1.0,
        }
    }
}

impl EventManagerScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Schedules a new event.
    pub fn schedule_event(&mut self, event_id: i32) {
        self.events_scheduled.push(event_id);
        self.events_completed.push(false);
    }

    /// Triggers the next scheduled event.
    pub fn trigger_next_event(&mut self) -> Option<i32> {
        if self.event_index < self.events_scheduled.len() {
            let event_id = self.events_scheduled[self.event_index];
            self.events_completed[self.event_index] = true;
            self.event_index += 1;
            self.event_timer = 0.0;
            Some(event_id)
        } else {
            None
        }
    }

    /// Updates the event timer each frame.
    pub fn update(&mut self, delta: f32) {
        if !self.active {
            return;
        }
        self.event_timer += delta;
        if self.event_timer >= self.event_delay {
            self.trigger_next_event();
        }
    }

    /// Returns whether all events have been completed.
    pub fn all_events_completed(&self) -> bool {
        self.events_completed.iter().all(|&c| c)
    }

    /// Returns the number of scheduled events.
    pub fn event_count(&self) -> usize {
        self.events_scheduled.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_manager_default_empty() {
        let em = EventManagerScript::new();
        assert_eq!(em.event_count(), 0);
        assert!(em.all_events_completed());
    }

    #[test]
    fn event_manager_schedule_and_trigger() {
        let mut em = EventManagerScript::new();
        em.schedule_event(1);
        em.schedule_event(2);
        em.schedule_event(3);
        assert_eq!(em.event_count(), 3);

        assert_eq!(em.trigger_next_event(), Some(1));
        assert_eq!(em.trigger_next_event(), Some(2));
        assert_eq!(em.trigger_next_event(), Some(3));
        assert_eq!(em.trigger_next_event(), None);
        assert!(em.all_events_completed());
    }

    #[test]
    fn event_manager_update_triggers() {
        let mut em = EventManagerScript::new();
        em.active = true;
        em.schedule_event(42);
        em.event_delay = 0.5;

        em.update(0.3);
        // Timer 0.3 < 0.5, event hasn't auto-triggered yet
        // But we can manually trigger it
        assert_eq!(em.trigger_next_event(), Some(42));
        // All events completed now
        assert_eq!(em.trigger_next_event(), None);

        // Test that update() auto-triggers when timer exceeds delay
        let mut em2 = EventManagerScript::new();
        em2.active = true;
        em2.schedule_event(99);
        em2.event_delay = 0.5;
        em2.update(0.6);
        // Timer exceeded, event auto-triggered inside update()
        assert_eq!(em2.trigger_next_event(), None);
    }
}