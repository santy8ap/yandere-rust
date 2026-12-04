// ClubManagerScript content
use crate::enums::{ClubType, PersonaType};
use crate::student_manager::StudentManager;
use crate::yandere_script::YandereScript;

#[derive(Debug, Clone)]
pub struct ClubBenefit {
    pub stat_bonuses: std::collections::HashMap<String, f32>,
    pub special_abilities: Vec<String>,
    pub reputation_bonus: i32,
}

#[derive(Debug, Clone)]
pub struct ClubSchedule {
    pub practice_days: Vec<u8>,
    pub start_time: f32,
    pub end_time: f32,
    pub location_entity: Option<usize>,
}


#[derive(Debug, Clone)]
pub struct ClubManagerScript {
    pub emergency_shower_entity: Option<usize>,
    pub shoulder_camera_entity: Option<usize>,
    pub student_manager_id: Option<usize>,
    pub computer_games_entity: Option<usize>,
    pub club_members: std::collections::HashMap<ClubType, Vec<usize>>,
    pub club_leaders: std::collections::HashMap<ClubType, Option<usize>>,
    pub club_rooms: std::collections::HashMap<ClubType, usize>,
    pub club_benefits: std::collections::HashMap<ClubType, ClubBenefit>,
    pub club_activities_active: std::collections::HashMap<ClubType, bool>,
    pub practice_schedules: std::collections::HashMap<ClubType, ClubSchedule>,
    pub reputation_requirements: std::collections::HashMap<ClubType, i32>,
    pub club_capacities: std::collections::HashMap<ClubType, usize>,
    pub yandere_club: Option<ClubType>,
    pub join_cooldown: f32,
    pub join_cooldown_timer: f32,
    pub activity_timer: f32,
    pub shower_active: bool,
    pub shower_timer: f32,
    pub club_music_entity: Option<usize>,
    pub activity_sound_entity: Option<usize>,
}
