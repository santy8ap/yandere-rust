use std::cmp::Ordering;

#[derive(Debug)]
pub(super) struct RealtimeWait {
    seconds: f32,
    deadline: Option<f32>,
}

impl RealtimeWait {
    pub(super) fn new(seconds: f32) -> Self {
        Self {
            seconds,
            deadline: None,
        }
    }

    /// The first poll samples the clock separately for setting and checking the deadline.
    pub(super) fn elapsed(&mut self, mut realtime: impl FnMut() -> f32) -> bool {
        let deadline = self
            .deadline
            .get_or_insert_with(|| realtime() + self.seconds);
        // An unordered comparison also ends the wait.
        realtime().partial_cmp(deadline) != Some(Ordering::Less)
    }
}
