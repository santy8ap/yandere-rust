//! Original simulation rules: NPC routines, witness reactions and reputation.
//!
//! Everything here is engine-independent and serialisable.  The Bevy layer
//! (`yandere_game::npc_ai`, `yandere_game::reputation`) feeds these types
//! positions, time and player conduct, and applies their results.
//!
//! ```text
//! schedule   — where an NPC should be at a given time of day
//! awareness  — Calm / Suspicious / Scared state machine per NPC
//! reputation — global standing that witness reactions change
//! ```

pub mod awareness;
pub mod reputation;
pub mod schedule;
