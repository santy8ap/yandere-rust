//! Port of `TopicJson.cs`.

use std::path::PathBuf;

use crate::enums::ClubType;
use crate::json_data::{self, JsonDataError};
use crate::tf_utils;
use crate::game_globals;

#[derive(Clone, Debug, Default)]
pub struct TopicJson {
    /// The original allocates `new int[26]` and fills indices 1..=25.
    topics: [i32; 26],
}

impl TopicJson {
    pub fn file_path() -> PathBuf {
        let filename = if game_globals::eighties() {
            "EightiesTopics.json"
        } else {
            "Topics.json"
        };
        json_data::folder_path().join(filename)
    }

    pub fn load_from_json(path: impl Into<PathBuf>) -> Result<Vec<Option<TopicJson>>, JsonDataError> {
        let mut topics = vec![None; 101];
        for entry in json_data::deserialize(path.into())? {
            let id = tf_utils::load_int(&entry, "ID");
            if id == 0 {
                break;
            }
            if !(0..topics.len() as i32).contains(&id) {
                return Err(JsonDataError::Invalid(format!(
                    "topic ID {id} outside 0..={}",
                    topics.len() - 1
                )));
            }
            let mut topic = TopicJson::default();
            for index in 1..=25 {
                topic.topics[index] = tf_utils::load_int(&entry, &index.to_string());
            }
            topics[id as usize] = Some(topic);
        }
        Ok(topics)
    }

    pub fn topics(&self) -> &[i32; 26] {
        &self.topics
    }

    pub fn set_topics(&mut self, value: [i32; 26]) {
        self.topics = value;
    }

    pub fn topic(&self, index: usize) -> i32 {
        self.topics[index]
    }

    pub fn set_topic(&mut self, index: usize, value: i32) {
        self.topics[index] = value;
    }

    /// Convenience for code that wants a club id at a given topic slot.
    pub fn club(&self, index: usize) -> Option<ClubType> {
        crate::enums::EnumInt::from_i32(self.topics[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Topics.json")
    }

    #[test]
    fn loads_real_topics_json() {
        let topics = TopicJson::load_from_json(data_path()).expect("Topics.json");
        assert_eq!(topics.len(), 101);
        let taro = topics[1].as_ref().expect("topic 1");
        assert_eq!(taro.topic(1), 0);
        assert_eq!(taro.topic(2), 1);
        assert_eq!(taro.topic(25), 0);
        assert!(topics[0].is_none());
        assert!(topics[100].is_some());
    }
}
