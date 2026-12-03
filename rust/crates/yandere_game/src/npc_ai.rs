//! NPC daily routines and witness reactions.
//!
//! The rules live in `yandere_core::sim`; this plugin feeds them the clock,
//! positions and the player's conduct, and applies the results.
//!
//! Each frame, in order:
//! 1. [`NpcAiSet::Perception`] — what each NPC sees and how it feels about
//!    it.  State changes go out as [`AwarenessChanged`] messages.
//! 2. [`NpcAiSet::Routine`] — which schedule entry is active and where that
//!    is.
//! 3. [`NpcAiSet::Movement`] — calm NPCs walk their routine, suspicious ones
//!    stop and watch the player, scared ones run away.

mod perception;
mod routine;

use bevy::prelude::*;

use crate::game_state::YandereGameState;

pub use perception::{AwarenessChanged, AwarenessSettings, PlayerConduct};
pub use routine::WorldTime;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum NpcAiSet {
    Perception,
    Routine,
    Movement,
}

pub struct NpcAiPlugin;

impl Plugin for NpcAiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldTime>()
            .init_resource::<PlayerConduct>()
            .init_resource::<AwarenessSettings>()
            .insert_resource(routine::demo_waypoints())
            .add_message::<AwarenessChanged>()
            .configure_sets(
                Update,
                (NpcAiSet::Perception, NpcAiSet::Routine, NpcAiSet::Movement)
                    .chain()
                    .run_if(is_playing),
            )
            .add_systems(Startup, routine::spawn_demo_npcs)
            .add_systems(
                Update,
                (
                    (perception::track_player_conduct, perception::update_awareness)
                        .chain()
                        .in_set(NpcAiSet::Perception),
                    (routine::sync_world_time, routine::follow_schedule)
                        .chain()
                        .in_set(NpcAiSet::Routine),
                    routine::move_npcs.in_set(NpcAiSet::Movement),
                    perception::tint_by_awareness.after(NpcAiSet::Perception),
                ),
            );
    }
}

fn is_playing(game: Res<YandereGameState>) -> bool {
    game.is_playing()
}
