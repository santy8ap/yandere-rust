//! Integration of `yandere_core::interaction::InteractionSystem` with Bevy.
//!
//! Tracks student↔player interactions (following, gossiping, club activities,
//! ...) and ticks their timers each frame.

use bevy::prelude::*;

use yandere_core::enums::StudentInteractionType;
use yandere_core::interaction::InteractionSystem;

use crate::game_state::GameSet;
use crate::player::YandereState;

#[derive(Resource, Default)]
pub struct StudentInteractions(pub InteractionSystem);

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StudentInteractions>()
            .add_systems(Update, tick_interactions.in_set(GameSet::World));
    }
}

impl StudentInteractions {
    pub fn start(&mut self, student_id: usize, ty: StudentInteractionType, duration: f32) {
        self.0.start(student_id, ty, duration);
    }

    pub fn end(&mut self, student_id: usize) {
        self.0.end(student_id);
    }

    pub fn count(&self) -> usize {
        self.0.count()
    }
}

pub(crate) fn tick_interactions(
    time: Res<Time>,
    mut interactions: ResMut<StudentInteractions>,
    mut player: ResMut<YandereState>,
) {
    interactions.0.tick(time.delta_secs());
    player.0.followers.retain(|id| {
        interactions
            .0
            .get(*id)
            .is_some_and(|i| i.ty == StudentInteractionType::FollowingPlayer)
    });
}
