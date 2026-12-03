//! Faithful Rust port of Yandere Simulator's `Assembly-CSharp` game logic.
//!
//! This crate is generated/ported directly from the shipped decompiled
//! assembly.  It contains the save system, globals, clock/date logic and the
//! JSON data model.  Unity presentation code is replaced by a native Bevy
//! layer in a separate crate.

pub mod about;
pub mod achievement_popup;
pub mod bucket_contents;
pub mod calendar;
pub mod cardinal_direction;
pub mod class;
pub mod clock;
pub mod club;
pub mod club_manager;
pub mod club_window;
pub mod counselor;
pub mod credit_json;
pub mod credits;
pub mod credits_label;
pub mod date_and_time;
pub mod dating;
pub mod ddr;
pub mod disclaimer;
pub mod enums;
pub mod event_manager;
pub mod game_state;
pub mod gamepad_switcher;
pub mod generic_eighties_task;
pub mod globals;
pub mod globals_helper;
pub mod interaction;
pub mod json_data;
pub mod keys_helper;
pub mod love_manager;
pub mod math;
pub mod misc_json;
pub mod modern_rival_task;
pub mod modern_task_prompt;
pub mod names;
pub mod notification;
pub mod persona;
pub mod pose_data;
pub mod prefs;
pub mod range_int;
pub mod reputation;
pub mod resolution;
pub mod schedule_block;
pub mod scheduled_event_time;
pub mod scheme_manager;
pub mod school_atmosphere;
pub mod school_clock;
pub mod sim;
pub mod small_types;
pub mod social;
pub mod sponsor;
pub mod stance;
mod streaming_text;
pub mod student_json;
pub mod student_routine;
pub mod task_kitten;
pub mod task_list;
pub mod task_manager;
pub mod task_minigame;
pub mod task_pickup;
pub mod task_save_data;
pub mod task_tape_player;
pub mod task_window;
pub mod tf_utils;
pub mod timer;
pub mod title_checklist;
pub mod topic_json;
pub mod welcome;
pub mod witness;
pub mod witness_memory;

// Convenient top-level paths used by the generated globals and by ported game
// scripts (`GameGlobals.Profile` -> `game_globals::profile()`).
pub use globals::{game_globals, option_globals};

/// Re-export of every generated globals module for call sites that prefer a
/// flat namespace.
pub use globals::*;
