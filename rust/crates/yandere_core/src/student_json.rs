//! Port of `StudentJson.cs`.
//!
//! Loading is deliberately faithful: 101 slots, Ayano hardcoded at index 0,
//! `LoveSick`/`HighPopulation` name substitutions, and schedule strings split
//! on `_` with invariant float parsing.  Invalid ids or mismatched schedule
//! arrays are reported as errors instead of causing an index panic.

use std::path::PathBuf;

use crate::enums::{ClubType, EnumInt, PersonaType};
use serde::{Deserialize, Serialize};
use crate::json_data::{self, JsonDataError};
use crate::schedule_block::ScheduleBlock;
use crate::tf_utils;
use crate::{game_globals, option_globals};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StudentJson {
    name: String,
    realname: String,
    gender: i32,
    class_id: i32,
    seat: i32,
    club: ClubType,
    persona: PersonaType,
    crush: i32,
    breast_size: f32,
    strength: i32,
    hairstyle: String,
    color: String,
    eyes: String,
    eye_type: String,
    stockings: String,
    accessory: String,
    info: String,
    schedule_blocks: Vec<ScheduleBlock>,
    success: bool,
    hair_r: i32,
    hair_g: i32,
    hair_b: i32,
    eye_r: i32,
    eye_g: i32,
    eye_b: i32,
}

impl Default for StudentJson {
    fn default() -> Self {
        Self {
            name: String::new(),
            realname: String::new(),
            gender: 0,
            class_id: 0,
            seat: 0,
            club: ClubType::None,
            persona: PersonaType::None,
            crush: 0,
            breast_size: 0.0,
            strength: 0,
            hairstyle: String::new(),
            color: String::new(),
            eyes: String::new(),
            eye_type: String::new(),
            stockings: String::new(),
            accessory: String::new(),
            info: String::new(),
            schedule_blocks: Vec::new(),
            success: false,
            hair_r: 0,
            hair_g: 0,
            hair_b: 0,
            eye_r: 0,
            eye_g: 0,
            eye_b: 0,
        }
    }
}

impl StudentJson {
    pub fn file_path() -> PathBuf {
        let filename = if game_globals::eighties() {
            "Eighties.json"
        } else {
            "Students.json"
        };
        json_data::folder_path().join(filename)
    }

    pub fn load_from_json(path: impl Into<PathBuf>) -> Result<Vec<StudentJson>, JsonDataError> {
        let mut students = vec![StudentJson::default(); 101];
        students[0].name = "Ayano Aishi".to_owned();
        students[0].gender = 0;
        students[0].class_id = 21;
        students[0].seat = 13;
        students[0].crush = 1;
        students[0].breast_size = 1.0;
        students[0].hairstyle = "1".to_owned();
        students[0].color = "Default".to_owned();
        students[0].eyes = "Default".to_owned();
        students[0].eye_type = "Ayano".to_owned();
        students[0].stockings = "Black".to_owned();
        students[0].accessory = "0".to_owned();
        students[0].info = String::new();

        let entries = json_data::deserialize(path.into())?;
        for entry in entries {
            let id = tf_utils::load_int(&entry, "ID");
            if id == 0 {
                break;
            }
            if !(0..students.len() as i32).contains(&id) {
                return Err(JsonDataError::Invalid(format!(
                    "student ID {id} outside 0..={}",
                    students.len() - 1
                )));
            }
            let student = &mut students[id as usize];
            student.name = tf_utils::load_string(&entry, "Name");
            student.realname = tf_utils::load_string(&entry, "RealName");
            student.gender = tf_utils::load_int(&entry, "Gender");
            student.class_id = tf_utils::load_int(&entry, "Class");
            student.seat = tf_utils::load_int(&entry, "Seat");
            student.club = ClubType::from_i32(tf_utils::load_int(&entry, "Club"))
                .unwrap_or(ClubType::None);
            student.persona = PersonaType::from_i32(tf_utils::load_int(&entry, "Persona"))
                .unwrap_or(PersonaType::None);
            student.crush = tf_utils::load_int(&entry, "Crush");
            student.breast_size = tf_utils::load_float(&entry, "BreastSize");
            student.strength = tf_utils::load_int(&entry, "Strength");
            student.hairstyle = tf_utils::load_string(&entry, "Hairstyle");
            student.color = tf_utils::load_string(&entry, "Color");
            student.eyes = tf_utils::load_string(&entry, "Eyes");
            student.eye_type = tf_utils::load_string(&entry, "EyeType");
            student.stockings = tf_utils::load_string(&entry, "Stockings");
            student.accessory = tf_utils::load_string(&entry, "Accessory");
            student.info = tf_utils::load_string(&entry, "Info");

            if game_globals::love_sick() && !student.realname.is_empty() {
                student.name = std::mem::take(&mut student.realname);
                student.realname = String::new();
            }
            if option_globals::high_population() && student.name == "Unknown" {
                student.name = "Random".to_owned();
            }

            let times = construct_temp_float_array(&tf_utils::load_string(&entry, "ScheduleTime"));
            let destinations = construct_temp_string_array(&tf_utils::load_string(
                &entry,
                "ScheduleDestination",
            ));
            let actions =
                construct_temp_string_array(&tf_utils::load_string(&entry, "ScheduleAction"));
            // The original allocates `new ScheduleBlock[array3.Length]` and
            // indexes the destination/action arrays, so extra destination or
            // action entries are silently ignored.  A shorter array would
            // throw IndexOutOfRangeException; report that as an error.
            if destinations.len() < times.len() || actions.len() < times.len() {
                return Err(JsonDataError::Invalid(format!(
                    "student {id}: schedule arrays too short ({} / {} / {})",
                    times.len(),
                    destinations.len(),
                    actions.len()
                )));
            }
            student.schedule_blocks = times
                .into_iter()
                .zip(destinations)
                .zip(actions)
                .map(|((time, destination), action)| ScheduleBlock::new(time, destination, action))
                .collect();
            student.success = true;
        }
        Ok(students)
    }

    // C# auto-property surface ------------------------------------------------

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    pub fn real_name(&self) -> &str {
        &self.realname
    }

    pub fn set_real_name(&mut self, value: impl Into<String>) {
        self.realname = value.into();
    }

    pub fn gender(&self) -> i32 {
        self.gender
    }

    pub fn set_gender(&mut self, value: i32) {
        self.gender = value;
    }

    pub fn class(&self) -> i32 {
        self.class_id
    }

    pub fn set_class(&mut self, value: i32) {
        self.class_id = value;
    }

    pub fn seat(&self) -> i32 {
        self.seat
    }

    pub fn set_seat(&mut self, value: i32) {
        self.seat = value;
    }

    pub fn club(&self) -> ClubType {
        self.club
    }

    pub fn set_club(&mut self, value: ClubType) {
        self.club = value;
    }

    pub fn persona(&self) -> PersonaType {
        self.persona
    }

    pub fn set_persona(&mut self, value: PersonaType) {
        self.persona = value;
    }

    pub fn crush(&self) -> i32 {
        self.crush
    }

    pub fn set_crush(&mut self, value: i32) {
        self.crush = value;
    }

    pub fn breast_size(&self) -> f32 {
        self.breast_size
    }

    pub fn set_breast_size(&mut self, value: f32) {
        self.breast_size = value;
    }

    pub fn strength(&self) -> i32 {
        self.strength
    }

    pub fn set_strength(&mut self, value: i32) {
        self.strength = value;
    }

    pub fn hairstyle(&self) -> &str {
        &self.hairstyle
    }

    pub fn set_hairstyle(&mut self, value: impl Into<String>) {
        self.hairstyle = value.into();
    }

    pub fn color(&self) -> &str {
        &self.color
    }

    pub fn set_color(&mut self, value: impl Into<String>) {
        self.color = value.into();
    }

    pub fn eyes(&self) -> &str {
        &self.eyes
    }

    pub fn set_eyes(&mut self, value: impl Into<String>) {
        self.eyes = value.into();
    }

    pub fn eye_type(&self) -> &str {
        &self.eye_type
    }

    pub fn set_eye_type(&mut self, value: impl Into<String>) {
        self.eye_type = value.into();
    }

    pub fn stockings(&self) -> &str {
        &self.stockings
    }

    pub fn set_stockings(&mut self, value: impl Into<String>) {
        self.stockings = value.into();
    }

    pub fn accessory(&self) -> &str {
        &self.accessory
    }

    pub fn set_accessory(&mut self, value: impl Into<String>) {
        self.accessory = value.into();
    }

    pub fn info(&self) -> &str {
        &self.info
    }

    pub fn set_info(&mut self, value: impl Into<String>) {
        self.info = value.into();
    }

    pub fn schedule_blocks(&self) -> &[ScheduleBlock] {
        &self.schedule_blocks
    }

    pub fn set_schedule_blocks(&mut self, value: Vec<ScheduleBlock>) {
        self.schedule_blocks = value;
    }

    pub fn success(&self) -> bool {
        self.success
    }

    pub fn hair_r(&self) -> i32 {
        self.hair_r
    }

    pub fn set_hair_r(&mut self, value: i32) {
        self.hair_r = value;
    }

    pub fn hair_g(&self) -> i32 {
        self.hair_g
    }

    pub fn set_hair_g(&mut self, value: i32) {
        self.hair_g = value;
    }

    pub fn hair_b(&self) -> i32 {
        self.hair_b
    }

    pub fn set_hair_b(&mut self, value: i32) {
        self.hair_b = value;
    }

    pub fn eye_r(&self) -> i32 {
        self.eye_r
    }

    pub fn set_eye_r(&mut self, value: i32) {
        self.eye_r = value;
    }

    pub fn eye_g(&self) -> i32 {
        self.eye_g
    }

    pub fn set_eye_g(&mut self, value: i32) {
        self.eye_g = value;
    }

    pub fn eye_b(&self) -> i32 {
        self.eye_b
    }

    pub fn set_eye_b(&mut self, value: i32) {
        self.eye_b = value;
    }
}

fn construct_temp_float_array(text: &str) -> Vec<f32> {
    text.split('_')
        .map(|entry| entry.trim().parse::<f32>().unwrap_or(0.0))
        .collect()
}

fn construct_temp_string_array(text: &str) -> Vec<String> {
    text.split('_').map(str::to_owned).collect()
}

/// Convenience for callers that just want the default file.
pub fn load_default() -> Result<Vec<StudentJson>, JsonDataError> {
    StudentJson::load_from_json(StudentJson::file_path())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    fn data_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Students.json")
    }

    #[test]
    fn loads_real_students_json() {
        prefs::reset();
        let students = StudentJson::load_from_json(data_path()).expect("Students.json");
        assert_eq!(students.len(), 101);
        assert_eq!(students[0].name(), "Ayano Aishi");
        assert_eq!(students[0].class(), 21);
        assert_eq!(students[1].name(), "Taro Yamada");
        assert_eq!(students[1].class(), 32);
        assert_eq!(students[1].persona(), PersonaType::Loner);
        assert_eq!(students[1].schedule_blocks().len(), 10);
        assert_eq!(students[1].schedule_blocks()[0].time, 7.0);
        assert_eq!(students[1].schedule_blocks()[0].destination, "Spawn");
        assert!(students[1].success());
        assert!(!students[0].success());
        assert!(students[100].success());
    }

    #[test]
    fn love_sick_replaces_name_with_real_name() {
        prefs::reset();
        game_globals::set_love_sick(true);
        let students = StudentJson::load_from_json(data_path()).expect("Students.json");
        // Taro has no RealName in the shipped data, so his name stays.
        assert_eq!(students[1].name(), "Taro Yamada");
    }
}
