use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType, StudentActionType};
use crate::date_and_time::DayOfWeek;
use crate::student_json::StudentJson;
use crate::student_routine::{ActionContext, Destination, RoutineEvent, StudentRoutine};

/// StudentScript — runtime state for a single student.
/// Port of Assembly-CSharp.dll StudentScript (1019 fields, 191 methods).
/// This struct preserves the most critical fields for game logic.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StudentScript {
    // Core identity
    pub id: usize,
    pub json: StudentJson,
    pub routine: StudentRoutine,

    // Transform & movement
    pub position: (f32, f32, f32),
    pub destination: Destination,
    pub distance_to_dest: f32,
    pub target_rotation: (f32, f32, f32, f32), // Quaternion
    pub original_rotation: (f32, f32, f32, f32),
    pub original_plate_rotation: (f32, f32, f32, f32),

    // State flags
    pub alive: bool,
    pub active: bool,
    pub current_action: Option<StudentActionType>,
    pub has_paper: bool,
    pub state_timer: f32,
    pub personal_reputation: f32,
    pub is_rival: bool,
    pub rival_state: Option<RivalState>,

    // Manager references (stored as indices)
    pub student_manager_id: Option<usize>,
    pub club_manager_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub police_id: Option<usize>,
    pub clock_id: Option<usize>,
    pub prompt_id: Option<usize>,
    pub event_manager_id: Option<usize>,

    // Event & sabotage systems
    pub event_to_sabotage_id: Option<usize>,
    pub cooking_event_id: Option<usize>,
    pub moving_event_id: Option<usize>,
    pub phone_event_id: Option<usize>,
    pub toilet_event_id: Option<usize>,

    // Detection & awareness
    pub detection_marker_id: Option<usize>,
    pub witness_camera_id: Option<usize>,
    pub camera_effects_id: Option<usize>,
    pub dramatic_camera_id: Option<usize>,

    // Student interactions
    pub distraction_target_id: Option<usize>,
    pub follow_target_id: Option<usize>,
    pub hunt_target_id: Option<usize>,
    pub target_student_id: Option<usize>,
    pub my_reporter_id: Option<usize>,
    pub my_teacher_id: Option<usize>,
    pub partner_id: Option<usize>,
    pub follower_id: Option<usize>,
    pub student_to_mourn_id: Option<usize>,
    pub distractor_id: Option<usize>,
    pub distractor2_id: Option<usize>,

    // Combat & weapons
    pub my_weapon_id: Option<usize>,
    pub weapon_to_take_away_id: Option<usize>,
    pub ragdoll_id: Option<usize>,
    pub corpse_id: Option<usize>,
    pub obstacle_id: Option<usize>,
    pub struggle_bar_id: Option<usize>,

    // Social & dialogue
    pub dialogue_wheel_id: Option<usize>,
    pub subtitle_id: Option<usize>,
    pub talk_id: Option<usize>,
    pub cheer_id: Option<usize>,
    pub simple_look_id: Option<usize>,

    // Clubs & activities
    pub changing_booth_id: Option<usize>,
    pub shoe_removal_id: Option<usize>,
    pub light_switch_id: Option<usize>,
    pub grading_paper_id: Option<usize>,
    pub drinking_fountain_id: Option<usize>,
    pub radio_id: Option<usize>,
    pub pickpocket_id: Option<usize>,

    // Cosmetics & accessories
    pub chesster_attacher_id: Option<usize>,
    pub taro_apron_id: Option<usize>,
    pub bone_sets_id: Option<usize>,
    pub cosmetic_id: Option<usize>,
    pub osana_hair_l_id: Option<usize>,
    pub osana_hair_r_id: Option<usize>,
    pub mai_hair_id: Option<usize>,
    pub miyuki_id: Option<usize>,

    // Save/Load identifiers
    pub blood_spawner_identifier_id: Option<usize>,
    pub bento_identifier_id: Option<usize>,
    pub hips_identifier_id: Option<usize>,
    pub yan_save_id: Option<usize>,

    // Pathfinding & AI
    pub pathfinding_id: Option<usize>,

    // Countdowns & timers
    pub follow_countdown_id: Option<usize>,
    pub countdown_id: Option<usize>,

    // Smartphone & UI
    pub smart_phone_screen_id: Option<usize>,
    pub chemist_scanner_id: Option<usize>,
    pub chase_selective_grayscale_id: Option<usize>,
    pub smart_phone_selective_grayscale_id: Option<usize>,
    pub hand_selective_grayscale_id: Option<usize>,
    pub selective_grayscale_id: Option<usize>,

    // Bento & items
    pub my_bento_id: Option<usize>,
    pub puzzle_cube_id: Option<usize>,

    // Broken state
    pub broken_id: Option<usize>,

    // Vomit
    pub vomit_door_id: Option<usize>,

    // Snap
    pub snap_student_id: Option<usize>,

    // Blood
    pub clean_up_id: Option<usize>,

    // Personality
    pub persona: PersonaType,
    pub club: ClubType,
    pub class_id: i32,
    pub seat: i32,
    pub crush: i32,
    pub strength: i32,
    pub reputation: f32,
}

impl Default for StudentScript {
    fn default() -> Self {
        Self {
            id: 0,
            json: StudentJson::default(),
            routine: StudentRoutine::default(),
            position: (0.0, 0.0, 0.0),
            destination: Destination::default(),
            distance_to_dest: 0.0,
            target_rotation: (0.0, 0.0, 0.0, 1.0),
            original_rotation: (0.0, 0.0, 0.0, 1.0),
            original_plate_rotation: (0.0, 0.0, 0.0, 1.0),
            alive: true,
            active: true,
            current_action: None,
            has_paper: false,
            state_timer: 0.0,
            personal_reputation: 0.0,
            is_rival: false,
            rival_state: None,
            student_manager_id: None,
            club_manager_id: None,
            yandere_id: None,
            police_id: None,
            clock_id: None,
            prompt_id: None,
            event_manager_id: None,
            event_to_sabotage_id: None,
            cooking_event_id: None,
            moving_event_id: None,
            phone_event_id: None,
            toilet_event_id: None,
            detection_marker_id: None,
            witness_camera_id: None,
            camera_effects_id: None,
            dramatic_camera_id: None,
            distraction_target_id: None,
            follow_target_id: None,
            hunt_target_id: None,
            target_student_id: None,
            my_reporter_id: None,
            my_teacher_id: None,
            partner_id: None,
            follower_id: None,
            student_to_mourn_id: None,
            distractor_id: None,
            distractor2_id: None,
            my_weapon_id: None,
            weapon_to_take_away_id: None,
            ragdoll_id: None,
            corpse_id: None,
            obstacle_id: None,
            struggle_bar_id: None,
            dialogue_wheel_id: None,
            subtitle_id: None,
            talk_id: None,
            cheer_id: None,
            simple_look_id: None,
            changing_booth_id: None,
            shoe_removal_id: None,
            light_switch_id: None,
            grading_paper_id: None,
            drinking_fountain_id: None,
            radio_id: None,
            pickpocket_id: None,
            chesster_attacher_id: None,
            taro_apron_id: None,
            bone_sets_id: None,
            cosmetic_id: None,
            osana_hair_l_id: None,
            osana_hair_r_id: None,
            mai_hair_id: None,
            miyuki_id: None,
            blood_spawner_identifier_id: None,
            bento_identifier_id: None,
            hips_identifier_id: None,
            yan_save_id: None,
            pathfinding_id: None,
            follow_countdown_id: None,
            countdown_id: None,
            smart_phone_screen_id: None,
            chemist_scanner_id: None,
            chase_selective_grayscale_id: None,
            smart_phone_selective_grayscale_id: None,
            hand_selective_grayscale_id: None,
            selective_grayscale_id: None,
            my_bento_id: None,
            puzzle_cube_id: None,
            broken_id: None,
            vomit_door_id: None,
            snap_student_id: None,
            clean_up_id: None,
            persona: PersonaType::None,
            club: ClubType::None,
            class_id: 0,
            seat: 0,
            crush: 0,
            strength: 0,
            reputation: 0.0,
        }
    }
}

/// Rival-specific state machine.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum RivalState {
    Unaware,
    Suspicious,
    Active,
    Eliminated(RivalEliminationMethod),
}

/// How a rival was eliminated (matches original enum).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum RivalEliminationMethod {
    Befriended,
    Betrayed,
    Expelled,
    Murdered,
    Rejected,
    Matchmade,
}

impl StudentScript {
    /// Create a new StudentScript from JSON data.
    pub fn new(id: usize, json: StudentJson, teacher: bool) -> Result<Self, &'static str> {
        if json.schedule_blocks().is_empty() {
            return Err("Student has no schedule");
        }
        let ctx = ActionContext::new(json.persona(), json.club());
        let routine = StudentRoutine::new(json.schedule_blocks().to_vec(), &ctx, teacher);

        let is_rival = matches!(json.persona(), PersonaType::Nemesis); // Simplified

        let mut script = Self {
            id,
            json,
            routine,
            alive: true,
            active: true,
            is_rival,
            ..Default::default()
        };

        // Set persona/club from JSON
        script.persona = script.json.persona();
        script.club = script.json.club();
        script.class_id = script.json.class();
        script.seat = script.json.seat();
        script.crush = script.json.crush();
        script.strength = script.json.strength();

        Ok(script)
    }

    /// Initialize manager references (called after all scripts are created).
    pub fn initialize_references(
        &mut self,
        student_manager_id: usize,
        club_manager_id: usize,
        yandere_id: usize,
        police_id: usize,
        clock_id: usize,
        prompt_id: usize,
        event_manager_id: usize,
    ) {
        self.student_manager_id = Some(student_manager_id);
        self.club_manager_id = Some(club_manager_id);
        self.yandere_id = Some(yandere_id);
        self.police_id = Some(police_id);
        self.clock_id = Some(clock_id);
        self.prompt_id = Some(prompt_id);
        self.event_manager_id = Some(event_manager_id);
    }

    /// Get the current destination from the routine.
    pub fn current_destination(&self) -> Option<&Destination> {
        self.routine.destination()
    }

    /// Get the current action from the routine.
    pub fn current_action(&self) -> Option<StudentActionType> {
        self.routine.action()
    }

    /// Distance to current destination (engine must update this each frame).
    pub fn distance_to_destination(&self) -> f32 {
        self.distance_to_dest
    }

    /// Update the student's routine for the current hour.
    /// Returns any routine event that occurred.
    pub fn update_routine(&mut self, hour_time: f32, distance: f32, busy: bool) -> RoutineEvent {
        self.distance_to_dest = distance;
        self.routine.update(hour_time, distance, busy)
    }

    /// Called when the student finishes changing shoes.
    pub fn finish_changing_shoes(&mut self) -> RoutineEvent {
        self.routine.finish_changing_shoes()
    }

    /// Whether the student is currently indoors.
    pub fn is_indoors(&self) -> bool {
        self.routine.indoors()
    }

    /// Whether the student is leaving school.
    pub fn is_leaving(&self) -> bool {
        self.routine.leaving()
    }

    /// Whether the student is changing shoes.
    pub fn is_changing_shoes(&self) -> bool {
        self.routine.changing_shoes()
    }

    /// Get the student's persona.
    pub fn persona(&self) -> PersonaType {
        self.persona
    }

    /// Get the student's club.
    pub fn club(&self) -> ClubType {
        self.club
    }

    /// Get the student's name.
    pub fn name(&self) -> &str {
        self.json.name()
    }

    /// Get the student's class.
    pub fn class(&self) -> i32 {
        self.class_id
    }

    /// Get the student's seat.
    pub fn seat(&self) -> i32 {
        self.seat
    }

    /// Get the student's crush ID.
    pub fn crush(&self) -> i32 {
        self.crush
    }

    /// Get the student's strength.
    pub fn strength(&self) -> i32 {
        self.strength
    }

    /// Update student position (called by engine).
    pub fn update_position(&mut self, position: (f32, f32, f32)) {
        self.position = position;
    }

    /// Update target rotation (called by engine).
    pub fn update_target_rotation(&mut self, rotation: (f32, f32, f32, f32)) {
        self.target_rotation = rotation;
    }

    /// Take damage / die.
    pub fn die(&mut self) {
        self.alive = false;
        self.active = false;
    }

    /// Revive (for debugging/reset).
    pub fn revive(&mut self) {
        self.alive = true;
        self.active = true;
    }

    /// Set current action (for animation system).
    pub fn set_action(&mut self, action: StudentActionType) {
        self.current_action = Some(action);
        self.state_timer = 0.0;
    }

    /// Update state timer.
    pub fn update_state_timer(&mut self, delta_time: f32) {
        self.state_timer += delta_time;
    }

    /// Check if student can see Yandere.
    pub fn can_see_yandere(&self, yandere_position: (f32, f32, f32), max_distance: f32) -> bool {
        let dx = self.position.0 - yandere_position.0;
        let dz = self.position.2 - yandere_position.2;
        let distance_sq = dx * dx + dz * dz;
        distance_sq <= max_distance * max_distance
    }

    /// Get student's current weekday schedule block index.
    pub fn current_schedule_index(&self, weekday: DayOfWeek) -> Option<usize> {
        self.routine.get_schedule_index(weekday)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_default() {
        let student = StudentScript::default();
        assert_eq!(student.id, 0);
        assert!(student.alive);
        assert!(student.active);
    }

    #[test]
    fn rival_state_serialization() {
        let state = RivalState::Eliminated(RivalEliminationMethod::Befriended);
        let json = serde_json::to_string(&state).unwrap();
        assert!(json.contains("Befriended"));
    }

    #[test]
    fn student_action_update() {
        let mut student = StudentScript::default();
        student.set_action(StudentActionType::Patrol);
        assert_eq!(student.current_action, Some(StudentActionType::Patrol));
        assert_eq!(student.state_timer, 0.0);
    }
}