//! Faithful Rust port of Yandere Simulator's `Assembly-CSharp` game logic.
//!
//! This crate is generated/ported directly from the shipped decompiled
//! assembly.  It contains the save system, globals, clock/date logic and the
//! JSON data model.  Unity presentation code is replaced by a native Bevy
//! layer in a separate crate.

// State, persistence and shared types
pub mod enums;
pub mod game_state;
pub mod globals;
pub mod globals_helper;
pub mod keys_helper;
pub mod math;
pub mod names;
pub mod pose_data;
pub mod prefs;
pub mod range_int;
pub mod small_types;
pub mod tf_utils;

// Imported data
pub mod credit_json;
pub mod json_data;
pub mod misc_json;
pub mod schedule_block;
pub mod scheduled_event_time;
mod streaming_text;
pub mod student_json;
pub mod topic_json;

// School time and environment
pub mod calendar;
pub mod class;
pub mod clock;
pub mod date_and_time;
pub mod school_atmosphere;
pub mod school_clock;
pub mod timer;

// Clubs and activities
/// Clubs modules, also exported at the crate root for existing callers.
pub mod clubs;
pub use clubs::{
    club, club_activity, club_manager, club_manager_script, club_window, photography_club,
};

/// Minigames modules, also exported at the crate root for existing callers.
pub mod minigames;
pub use minigames::{combat_minigame, ddr, task_minigame};

// Tasks and rival events
/// Events modules, also exported at the crate root for existing callers.
pub mod events;
pub use events::{
    event_manager, modern_rival_scripts, osana_monday_before_class_event,
    osana_thursday_after_class_event,
};

pub mod generic_eighties_task;
pub mod modern_rival_task;
pub mod modern_task_prompt;
pub mod nemesis_script;
pub mod rival_elimination;
pub mod scheme_manager;
pub mod task_kitten;
pub mod task_list;
pub mod task_manager;
pub mod task_manager_script;
pub mod task_pickup;
pub mod save_data;
pub mod save_file;
pub mod task_save_data;
pub mod task_tape_player;
pub mod task_window;

// Students, player and social simulation
pub mod cardinal_direction;
pub mod class_script;
pub mod counselor;
pub mod dating;
pub mod dialogue;
pub mod info_chan;
pub mod interaction;
pub mod love_manager;
pub mod persona;
pub mod reputation;
pub mod sim;
pub mod social;
pub mod stance;
pub mod student_manager;
pub mod student_manager_detailed;
pub mod student_routine;
pub mod student_script;
pub mod witness;
pub mod witness_memory;
pub mod yandere_script;

// Objects, combat and cleanup
pub mod blood_cleaner_script;
pub mod blood_pool_script;
pub mod body_hiding_locker_script;
pub mod bucket_contents;
pub mod clean_up_script;
pub mod computer_games_script;
pub mod counselor_door_script;
pub mod cutscene_manager_script;
pub mod do_it_script;
pub mod generic_rival_bag_script;
pub mod incinerator_script;
pub mod pickup_script;
pub mod phone_script;
pub mod police_script;
pub mod prompt_bar_script;
pub mod ragdoll_script;
pub mod radio_script;
pub mod security_camera_manager_script;
pub mod settings_script;
pub mod tape_player_script;
pub mod tranq_case_script;
pub mod trash_can_script;
pub mod pause_screen_script;
pub mod weapon_script;
pub mod woodchipper_script;

// Dialogue, prompts and UI scripts
pub mod calendar_script;
pub mod delinquent_script;
pub mod delinquent_manager_script;
pub mod student_manager_script;
pub mod end_of_day_script;
pub mod event_manager_script;
pub mod dating_minigame_script;
pub mod pickpocket_minigame_script;
pub mod prompt_script;
pub mod schemes_script;
pub mod social_script;
pub mod student_info_script;
pub mod subtitle_script;
pub mod talking;

// Presentation and menus
pub mod about;
pub mod achievement_popup;
pub mod credits;
pub mod credits_label;
pub mod disclaimer;
pub mod gamepad_switcher;
pub mod gravure_photo_shoot_script;
pub mod heartbroken;
pub mod heartbroken_cursor;
pub mod menu;
pub mod notification;
pub mod resolution;
pub mod shoulder_camera;
pub mod snapped_yandere_script;
pub mod sponsor;
pub mod title_checklist;
pub mod welcome;
pub mod photography_club_script;

// Convenient top-level paths used by the generated globals and by ported game
// scripts (`GameGlobals.Profile` -> `game_globals::profile()`).
pub use globals::{game_globals, option_globals};

/// Re-export of every generated globals module for call sites that prefer a
/// flat namespace.
pub use globals::*;
