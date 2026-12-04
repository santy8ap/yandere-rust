//! Engine-independent port of the `*SaveData` snapshot types.
//!
//! `SaveFile` serializes a `SaveFileData` instance with `XmlSerializer`.
//! Most of its fields are plain values, but the original also uses
//! `SerializableHashSet<T>` / `SerializableDictionary<TKey, TValue>` classes
//! that implement `IXmlSerializable`.  Their XML is **not** the default
//! `XmlSerializer` shape: a set is written as
//!
//! ```xml
//! <photo>
//!     <Element><int>1</int></Element>
//! </photo>
//! ```
//!
//! and a dictionary as
//!
//! ```xml
//! <studentName>
//!     <Item>
//!         <Key><int>1</int></Key>
//!         <Value><string>Osana</string></Value>
//!     </Item>
//! </studentName>
//! ```
//!
//! The wrapper types below reproduce that layout exactly so the port can read
//! save files written by the original game and vice versa.
//!
//! The `ReadFromGlobals` / `WriteToGlobals` methods intentionally mirror the
//! shipped IL, including its quirks:
//!
//! * `PlayerSaveData.speedBonus` is serialized but never read or written.
//! * `StudentSaveData.studentSlave` is serialized but never read or written.
//! * `StudentSaveData.studentSanity` is read from the globals but never
//!   restored.
//! * `TaskSaveData.horudaPhoto` is read from the globals but never restored
//!   (the existing task port already documented this).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::date_and_time::DayOfWeek;
use crate::enums::ClubType;
use crate::globals::{
    application_globals, class_globals, club_globals, collectible_globals, conversation_globals,
    date_globals, dating_globals, event_globals, game_globals, home_globals, mission_mode_globals,
    option_globals, player_globals, pose_mode_globals, save_file_globals, scheme_globals,
    school_globals, senpai_globals, student_globals, yanvania_globals,
};
use crate::math::{Color, Vector2, Vector3};

// ---------------------------------------------------------------------------
// XML helpers for the original `SerializableHashSet` / `SerializableDictionary`
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct IntElement {
    int: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct FloatElement {
    float: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct StringElement {
    string: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct ClubTypeElement {
    #[serde(rename = "ClubType")]
    value: ClubType,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Vector2Element {
    #[serde(rename = "Vector2")]
    value: Vector2,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct ColorElement {
    #[serde(rename = "Color")]
    value: Color,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct PairXml {
    first: i32,
    second: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct PairElement {
    #[serde(rename = "SerializablePairOfInt32Int32")]
    pair: PairXml,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct SetXml<T> {
    #[serde(rename = "Element", default)]
    elements: Vec<T>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "K: Deserialize<'de>, V: Deserialize<'de>"))]
struct DictItemXml<K, V> {
    #[serde(rename = "Key")]
    key: K,
    #[serde(rename = "Value")]
    value: V,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "K: Deserialize<'de>, V: Deserialize<'de>"))]
struct DictXml<K, V> {
    #[serde(rename = "Item", default)]
    items: Vec<DictItemXml<K, V>>,
}

macro_rules! collection_newtype {
    ($name:ident, $inner:ty) => {
        impl $name {
            pub fn new() -> Self {
                Self(<$inner>::new())
            }

            pub fn into_inner(self) -> $inner {
                self.0
            }

            pub fn as_inner(&self) -> &$inner {
                &self.0
            }

            pub fn as_inner_mut(&mut self) -> &mut $inner {
                &mut self.0
            }
        }

        impl std::ops::Deref for $name {
            type Target = $inner;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::DerefMut for $name {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl From<$inner> for $name {
            fn from(inner: $inner) -> Self {
                Self(inner)
            }
        }

        impl From<$name> for $inner {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

/// Port of `IntHashSet` (`SerializableHashSet<int>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntHashSet(pub BTreeSet<i32>);

collection_newtype!(IntHashSet, BTreeSet<i32>);

impl Serialize for IntHashSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let elements = self
            .0
            .iter()
            .map(|&int| IntElement { int })
            .collect::<Vec<_>>();
        SetXml { elements }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntHashSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = SetXml::<IntElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.elements
                .into_iter()
                .map(|element| element.int)
                .collect(),
        ))
    }
}

/// Port of `ClubTypeHashSet` (`SerializableHashSet<ClubType>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClubTypeHashSet(pub BTreeSet<ClubType>);

collection_newtype!(ClubTypeHashSet, BTreeSet<ClubType>);

impl Serialize for ClubTypeHashSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let elements = self
            .0
            .iter()
            .map(|&value| ClubTypeElement { value })
            .collect::<Vec<_>>();
        SetXml { elements }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ClubTypeHashSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = SetXml::<ClubTypeElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.elements
                .into_iter()
                .map(|element| element.value)
                .collect(),
        ))
    }
}

/// Port of `IntAndIntPairHashSet`
/// (`SerializableHashSet<SerializablePair<int, int>>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntAndIntPairHashSet(pub BTreeSet<(i32, i32)>);

collection_newtype!(IntAndIntPairHashSet, BTreeSet<(i32, i32)>);

impl Serialize for IntAndIntPairHashSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let elements = self
            .0
            .iter()
            .map(|&(first, second)| PairElement {
                pair: PairXml { first, second },
            })
            .collect::<Vec<_>>();
        SetXml { elements }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndIntPairHashSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = SetXml::<PairElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.elements
                .into_iter()
                .map(|element| (element.pair.first, element.pair.second))
                .collect(),
        ))
    }
}

/// Port of `IntAndIntDictionary` (`SerializableDictionary<int, int>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntAndIntDictionary(pub BTreeMap<i32, i32>);

collection_newtype!(IntAndIntDictionary, BTreeMap<i32, i32>);

impl Serialize for IntAndIntDictionary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let items = self
            .0
            .iter()
            .map(|(&key, &value)| DictItemXml {
                key: IntElement { int: key },
                value: IntElement { int: value },
            })
            .collect::<Vec<_>>();
        DictXml { items }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndIntDictionary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = DictXml::<IntElement, IntElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.items
                .into_iter()
                .map(|item| (item.key.int, item.value.int))
                .collect(),
        ))
    }
}

/// Port of `IntAndStringDictionary`
/// (`SerializableDictionary<int, string>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntAndStringDictionary(pub BTreeMap<i32, String>);

collection_newtype!(IntAndStringDictionary, BTreeMap<i32, String>);

impl Serialize for IntAndStringDictionary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let items = self
            .0
            .iter()
            .map(|(&key, value)| DictItemXml {
                key: IntElement { int: key },
                value: StringElement {
                    string: value.clone(),
                },
            })
            .collect::<Vec<_>>();
        DictXml { items }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndStringDictionary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = DictXml::<IntElement, StringElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.items
                .into_iter()
                .map(|item| (item.key.int, item.value.string))
                .collect(),
        ))
    }
}

/// Port of `IntAndFloatDictionary`
/// (`SerializableDictionary<int, float>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntAndFloatDictionary(pub BTreeMap<i32, f32>);

collection_newtype!(IntAndFloatDictionary, BTreeMap<i32, f32>);

impl Serialize for IntAndFloatDictionary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let items = self
            .0
            .iter()
            .map(|(&key, &value)| DictItemXml {
                key: IntElement { int: key },
                value: FloatElement { float: value },
            })
            .collect::<Vec<_>>();
        DictXml { items }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndFloatDictionary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = DictXml::<IntElement, FloatElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.items
                .into_iter()
                .map(|item| (item.key.int, item.value.float))
                .collect(),
        ))
    }
}

/// Port of `IntAndVector2Dictionary`
/// (`SerializableDictionary<int, UnityEngine.Vector2>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntAndVector2Dictionary(pub BTreeMap<i32, Vector2>);

collection_newtype!(IntAndVector2Dictionary, BTreeMap<i32, Vector2>);

impl Serialize for IntAndVector2Dictionary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let items = self
            .0
            .iter()
            .map(|(&key, &value)| DictItemXml {
                key: IntElement { int: key },
                value: Vector2Element { value },
            })
            .collect::<Vec<_>>();
        DictXml { items }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndVector2Dictionary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = DictXml::<IntElement, Vector2Element>::deserialize(deserializer)?;
        Ok(Self(
            xml.items
                .into_iter()
                .map(|item| (item.key.int, item.value.value))
                .collect(),
        ))
    }
}

/// Port of `IntAndColorDictionary`
/// (`SerializableDictionary<int, UnityEngine.Color>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntAndColorDictionary(pub BTreeMap<i32, Color>);

collection_newtype!(IntAndColorDictionary, BTreeMap<i32, Color>);

impl Serialize for IntAndColorDictionary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let items = self
            .0
            .iter()
            .map(|(&key, &value)| DictItemXml {
                key: IntElement { int: key },
                value: ColorElement { value },
            })
            .collect::<Vec<_>>();
        DictXml { items }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntAndColorDictionary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let xml = DictXml::<IntElement, ColorElement>::deserialize(deserializer)?;
        Ok(Self(
            xml.items
                .into_iter()
                .map(|item| (item.key.int, item.value.value))
                .collect(),
        ))
    }
}

// ---------------------------------------------------------------------------
// ApplicationSaveData
// ---------------------------------------------------------------------------

/// Port of `ApplicationSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplicationSaveData {
    #[serde(rename = "versionNumber")]
    pub version_number: f32,
}

impl ApplicationSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            version_number: application_globals::version_number(),
        }
    }

    pub fn write_to_globals(&self) {
        application_globals::set_version_number(self.version_number);
    }
}

// ---------------------------------------------------------------------------
// ClassSaveData
// ---------------------------------------------------------------------------

/// Port of `ClassSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassSaveData {
    pub biology: i32,
    #[serde(rename = "biologyBonus")]
    pub biology_bonus: i32,
    #[serde(rename = "biologyGrade")]
    pub biology_grade: i32,
    pub chemistry: i32,
    #[serde(rename = "chemistryBonus")]
    pub chemistry_bonus: i32,
    #[serde(rename = "chemistryGrade")]
    pub chemistry_grade: i32,
    pub language: i32,
    #[serde(rename = "languageBonus")]
    pub language_bonus: i32,
    #[serde(rename = "languageGrade")]
    pub language_grade: i32,
    pub physical: i32,
    #[serde(rename = "physicalBonus")]
    pub physical_bonus: i32,
    #[serde(rename = "physicalGrade")]
    pub physical_grade: i32,
    pub psychology: i32,
    #[serde(rename = "psychologyBonus")]
    pub psychology_bonus: i32,
    #[serde(rename = "psychologyGrade")]
    pub psychology_grade: i32,
}

impl ClassSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            biology: class_globals::biology(),
            biology_bonus: class_globals::biology_bonus(),
            biology_grade: class_globals::biology_grade(),
            chemistry: class_globals::chemistry(),
            chemistry_bonus: class_globals::chemistry_bonus(),
            chemistry_grade: class_globals::chemistry_grade(),
            language: class_globals::language(),
            language_bonus: class_globals::language_bonus(),
            language_grade: class_globals::language_grade(),
            physical: class_globals::physical(),
            physical_bonus: class_globals::physical_bonus(),
            physical_grade: class_globals::physical_grade(),
            psychology: class_globals::psychology(),
            psychology_bonus: class_globals::psychology_bonus(),
            psychology_grade: class_globals::psychology_grade(),
        }
    }

    pub fn write_to_globals(&self) {
        class_globals::set_biology(self.biology);
        class_globals::set_biology_bonus(self.biology_bonus);
        class_globals::set_biology_grade(self.biology_grade);
        class_globals::set_chemistry(self.chemistry);
        class_globals::set_chemistry_bonus(self.chemistry_bonus);
        class_globals::set_chemistry_grade(self.chemistry_grade);
        class_globals::set_language(self.language);
        class_globals::set_language_bonus(self.language_bonus);
        class_globals::set_language_grade(self.language_grade);
        class_globals::set_physical(self.physical);
        class_globals::set_physical_bonus(self.physical_bonus);
        class_globals::set_physical_grade(self.physical_grade);
        class_globals::set_psychology(self.psychology);
        class_globals::set_psychology_bonus(self.psychology_bonus);
        class_globals::set_psychology_grade(self.psychology_grade);
    }
}

// ---------------------------------------------------------------------------
// ClubSaveData
// ---------------------------------------------------------------------------

/// Port of `ClubSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClubSaveData {
    pub club: ClubType,
    #[serde(rename = "clubClosed")]
    pub club_closed: ClubTypeHashSet,
    #[serde(rename = "clubKicked")]
    pub club_kicked: ClubTypeHashSet,
    #[serde(rename = "quitClub")]
    pub quit_club: ClubTypeHashSet,
}

impl ClubSaveData {
    pub fn read_from_globals() -> Self {
        let club_closed = club_globals::keys_of_club_closed()
            .into_iter()
            .filter(|&club| club_globals::get_club_closed(club))
            .collect();
        let club_kicked = club_globals::keys_of_club_kicked()
            .into_iter()
            .filter(|&club| club_globals::get_club_kicked(club))
            .collect();
        let quit_club = club_globals::keys_of_quit_club()
            .into_iter()
            .filter(|&club| club_globals::get_quit_club(club))
            .collect();

        Self {
            club: club_globals::club(),
            club_closed: ClubTypeHashSet(club_closed),
            club_kicked: ClubTypeHashSet(club_kicked),
            quit_club: ClubTypeHashSet(quit_club),
        }
    }

    pub fn write_to_globals(&self) {
        club_globals::set_club(self.club);

        for &club in &self.club_closed.0 {
            club_globals::set_club_closed(club, true);
        }
        for &club in &self.club_kicked.0 {
            club_globals::set_club_kicked(club, true);
        }
        for &club in &self.quit_club.0 {
            club_globals::set_quit_club(club, true);
        }
    }
}

// ---------------------------------------------------------------------------
// CollectibleSaveData
// ---------------------------------------------------------------------------

/// Port of `CollectibleSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CollectibleSaveData {
    #[serde(rename = "basementTapeCollected")]
    pub basement_tape_collected: IntHashSet,
    #[serde(rename = "basementTapeListened")]
    pub basement_tape_listened: IntHashSet,
    #[serde(rename = "mangaCollected")]
    pub manga_collected: IntHashSet,
    #[serde(rename = "tapeCollected")]
    pub tape_collected: IntHashSet,
    #[serde(rename = "tapeListened")]
    pub tape_listened: IntHashSet,
}

impl CollectibleSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            basement_tape_collected: IntHashSet(
                collectible_globals::keys_of_basement_tape_collected()
                    .into_iter()
                    .filter(|&id| collectible_globals::get_basement_tape_collected(id))
                    .collect(),
            ),
            basement_tape_listened: IntHashSet(
                collectible_globals::keys_of_basement_tape_listened()
                    .into_iter()
                    .filter(|&id| collectible_globals::get_basement_tape_listened(id))
                    .collect(),
            ),
            manga_collected: IntHashSet(
                collectible_globals::keys_of_manga_collected()
                    .into_iter()
                    .filter(|&id| collectible_globals::get_manga_collected(id))
                    .collect(),
            ),
            tape_collected: IntHashSet(
                collectible_globals::keys_of_tape_collected()
                    .into_iter()
                    .filter(|&id| collectible_globals::get_tape_collected(id))
                    .collect(),
            ),
            tape_listened: IntHashSet(
                collectible_globals::keys_of_tape_listened()
                    .into_iter()
                    .filter(|&id| collectible_globals::get_tape_listened(id))
                    .collect(),
            ),
        }
    }

    pub fn write_to_globals(&self) {
        for &id in &self.basement_tape_collected.0 {
            collectible_globals::set_basement_tape_collected(id, true);
        }
        for &id in &self.basement_tape_listened.0 {
            collectible_globals::set_basement_tape_listened(id, true);
        }
        for &id in &self.manga_collected.0 {
            collectible_globals::set_manga_collected(id, true);
        }
        for &id in &self.tape_collected.0 {
            collectible_globals::set_tape_collected(id, true);
        }
        for &id in &self.tape_listened.0 {
            collectible_globals::set_tape_listened(id, true);
        }
    }
}

// ---------------------------------------------------------------------------
// ConversationSaveData
// ---------------------------------------------------------------------------

/// Port of `ConversationSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversationSaveData {
    #[serde(rename = "topicDiscovered")]
    pub topic_discovered: IntHashSet,
    #[serde(rename = "topicLearnedByStudent")]
    pub topic_learned_by_student: IntAndIntPairHashSet,
}

impl ConversationSaveData {
    pub fn read_from_globals() -> Self {
        let topic_discovered = conversation_globals::keys_of_topic_discovered()
            .into_iter()
            .filter(|&id| conversation_globals::get_topic_discovered(id))
            .collect();
        let topic_learned_by_student = conversation_globals::keys_of_topic_learned_by_student()
            .into_iter()
            .filter(|&(topic_id, student_id)| {
                conversation_globals::get_topic_learned_by_student(topic_id, student_id)
            })
            .collect();

        Self {
            topic_discovered: IntHashSet(topic_discovered),
            topic_learned_by_student: IntAndIntPairHashSet(topic_learned_by_student),
        }
    }

    pub fn write_to_globals(&self) {
        for &topic_id in &self.topic_discovered.0 {
            conversation_globals::set_topic_discovered(topic_id, true);
        }
        for &(topic_id, student_id) in &self.topic_learned_by_student.0 {
            conversation_globals::set_topic_learned_by_student(topic_id, student_id, true);
        }
    }
}

// ---------------------------------------------------------------------------
// DateSaveData
// ---------------------------------------------------------------------------

/// Port of `DateSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DateSaveData {
    pub week: i32,
    pub weekday: DayOfWeek,
}

impl DateSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            week: date_globals::week(),
            weekday: date_globals::weekday(),
        }
    }

    pub fn write_to_globals(&self) {
        date_globals::set_week(self.week);
        date_globals::set_weekday(self.weekday);
    }
}

// ---------------------------------------------------------------------------
// DatingSaveData
// ---------------------------------------------------------------------------

/// Port of `DatingSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DatingSaveData {
    pub affection: f32,
    #[serde(rename = "affectionLevel")]
    pub affection_level: f32,
    #[serde(rename = "complimentGiven")]
    pub compliment_given: IntHashSet,
    #[serde(rename = "suitorCheck")]
    pub suitor_check: IntHashSet,
    #[serde(rename = "suitorProgress")]
    pub suitor_progress: i32,
    #[serde(rename = "suitorTrait")]
    pub suitor_trait: IntAndIntDictionary,
    #[serde(rename = "topicDiscussed")]
    pub topic_discussed: IntHashSet,
    #[serde(rename = "traitDemonstrated")]
    pub trait_demonstrated: IntAndIntDictionary,
}

impl DatingSaveData {
    pub fn read_from_globals() -> Self {
        let compliment_given = dating_globals::keys_of_compliment_given()
            .into_iter()
            .filter(|&id| dating_globals::get_compliment_given(id))
            .collect();
        let suitor_check = dating_globals::keys_of_suitor_check()
            .into_iter()
            .filter(|&id| dating_globals::get_suitor_check(id))
            .collect();
        let suitor_trait = dating_globals::keys_of_suitor_trait()
            .into_iter()
            .map(|id| (id, dating_globals::get_suitor_trait(id)))
            .collect();
        let topic_discussed = dating_globals::keys_of_topic_discussed()
            .into_iter()
            .filter(|&id| dating_globals::get_topic_discussed(id))
            .collect();
        let trait_demonstrated = dating_globals::keys_of_trait_demonstrated()
            .into_iter()
            .map(|id| (id, dating_globals::get_trait_demonstrated(id)))
            .collect();

        Self {
            affection: dating_globals::affection(),
            affection_level: dating_globals::affection_level(),
            compliment_given: IntHashSet(compliment_given),
            suitor_check: IntHashSet(suitor_check),
            suitor_progress: dating_globals::suitor_progress(),
            suitor_trait: IntAndIntDictionary(suitor_trait),
            topic_discussed: IntHashSet(topic_discussed),
            trait_demonstrated: IntAndIntDictionary(trait_demonstrated),
        }
    }

    pub fn write_to_globals(&self) {
        dating_globals::set_affection(self.affection);
        dating_globals::set_affection_level(self.affection_level);

        for &id in &self.compliment_given.0 {
            dating_globals::set_compliment_given(id, true);
        }
        for &id in &self.suitor_check.0 {
            dating_globals::set_suitor_check(id, true);
        }

        dating_globals::set_suitor_progress(self.suitor_progress);

        for (&id, &value) in &self.suitor_trait.0 {
            dating_globals::set_suitor_trait(id, value);
        }
        for &id in &self.topic_discussed.0 {
            dating_globals::set_topic_discussed(id, true);
        }
        for (&id, &value) in &self.trait_demonstrated.0 {
            dating_globals::set_trait_demonstrated(id, value);
        }
    }
}

// ---------------------------------------------------------------------------
// EventSaveData
// ---------------------------------------------------------------------------

/// Port of `EventSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventSaveData {
    #[serde(rename = "befriendConversation")]
    pub befriend_conversation: bool,
    pub event1: bool,
    pub event2: bool,
    #[serde(rename = "kidnapConversation")]
    pub kidnap_conversation: bool,
    #[serde(rename = "livingRoom")]
    pub living_room: bool,
}

impl EventSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            befriend_conversation: event_globals::befriend_conversation(),
            event1: event_globals::event1(),
            event2: event_globals::event2(),
            kidnap_conversation: event_globals::kidnap_conversation(),
            living_room: event_globals::living_room(),
        }
    }

    pub fn write_to_globals(&self) {
        event_globals::set_befriend_conversation(self.befriend_conversation);
        event_globals::set_event1(self.event1);
        event_globals::set_event2(self.event2);
        event_globals::set_kidnap_conversation(self.kidnap_conversation);
        event_globals::set_living_room(self.living_room);
    }
}

// ---------------------------------------------------------------------------
// GameSaveData
// ---------------------------------------------------------------------------

/// Port of `GameSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameSaveData {
    #[serde(rename = "loveSick")]
    pub love_sick: bool,
    #[serde(rename = "masksBanned")]
    pub masks_banned: bool,
    pub paranormal: bool,
}

impl GameSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            love_sick: game_globals::love_sick(),
            masks_banned: game_globals::masks_banned(),
            paranormal: game_globals::paranormal(),
        }
    }

    pub fn write_to_globals(&self) {
        game_globals::set_love_sick(self.love_sick);
        game_globals::set_masks_banned(self.masks_banned);
        game_globals::set_paranormal(self.paranormal);
    }
}

// ---------------------------------------------------------------------------
// HomeSaveData
// ---------------------------------------------------------------------------

/// Port of `HomeSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeSaveData {
    #[serde(rename = "lateForSchool")]
    pub late_for_school: bool,
    pub night: bool,
    #[serde(rename = "startInBasement")]
    pub start_in_basement: bool,
}

impl HomeSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            late_for_school: home_globals::late_for_school(),
            night: home_globals::night(),
            start_in_basement: home_globals::start_in_basement(),
        }
    }

    pub fn write_to_globals(&self) {
        home_globals::set_late_for_school(self.late_for_school);
        home_globals::set_night(self.night);
        home_globals::set_start_in_basement(self.start_in_basement);
    }
}

// ---------------------------------------------------------------------------
// MissionModeSaveData
// ---------------------------------------------------------------------------

/// Port of `MissionModeSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MissionModeSaveData {
    #[serde(rename = "missionCondition")]
    pub mission_condition: IntAndIntDictionary,
    #[serde(rename = "missionDifficulty")]
    pub mission_difficulty: i32,
    #[serde(rename = "missionMode")]
    pub mission_mode: bool,
    #[serde(rename = "missionRequiredClothing")]
    pub mission_required_clothing: i32,
    #[serde(rename = "missionRequiredDisposal")]
    pub mission_required_disposal: i32,
    #[serde(rename = "missionRequiredWeapon")]
    pub mission_required_weapon: i32,
    #[serde(rename = "missionTarget")]
    pub mission_target: i32,
    #[serde(rename = "missionTargetName")]
    pub mission_target_name: String,
    #[serde(rename = "nemesisDifficulty")]
    pub nemesis_difficulty: i32,
}

impl MissionModeSaveData {
    pub fn read_from_globals() -> Self {
        let mission_condition = mission_mode_globals::keys_of_mission_condition()
            .into_iter()
            .map(|id| (id, mission_mode_globals::get_mission_condition(id)))
            .collect();

        Self {
            mission_condition: IntAndIntDictionary(mission_condition),
            mission_difficulty: mission_mode_globals::mission_difficulty(),
            mission_mode: mission_mode_globals::mission_mode(),
            mission_required_clothing: mission_mode_globals::mission_required_clothing(),
            mission_required_disposal: mission_mode_globals::mission_required_disposal(),
            mission_required_weapon: mission_mode_globals::mission_required_weapon(),
            mission_target: mission_mode_globals::mission_target(),
            mission_target_name: mission_mode_globals::mission_target_name(),
            nemesis_difficulty: mission_mode_globals::nemesis_difficulty(),
        }
    }

    pub fn write_to_globals(&self) {
        for (&id, &value) in &self.mission_condition.0 {
            mission_mode_globals::set_mission_condition(id, value);
        }
        mission_mode_globals::set_mission_difficulty(self.mission_difficulty);
        mission_mode_globals::set_mission_mode(self.mission_mode);
        mission_mode_globals::set_mission_required_clothing(self.mission_required_clothing);
        mission_mode_globals::set_mission_required_disposal(self.mission_required_disposal);
        mission_mode_globals::set_mission_required_weapon(self.mission_required_weapon);
        mission_mode_globals::set_mission_target(self.mission_target);
        mission_mode_globals::set_mission_target_name(self.mission_target_name.as_str());
        mission_mode_globals::set_nemesis_difficulty(self.nemesis_difficulty);
    }
}

// ---------------------------------------------------------------------------
// OptionSaveData
// ---------------------------------------------------------------------------

/// Port of `OptionSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionSaveData {
    #[serde(rename = "disableBloom")]
    pub disable_bloom: bool,
    #[serde(rename = "disableFarAnimations")]
    pub disable_far_animations: i32,
    #[serde(rename = "disableOutlines")]
    pub disable_outlines: bool,
    #[serde(rename = "disablePostAliasing")]
    pub disable_post_aliasing: bool,
    #[serde(rename = "enableShadows")]
    pub enable_shadows: bool,
    #[serde(rename = "drawDistance")]
    pub draw_distance: i32,
    #[serde(rename = "drawDistanceLimit")]
    pub draw_distance_limit: i32,
    pub fog: bool,
    #[serde(rename = "fpsIndex")]
    pub fps_index: i32,
    #[serde(rename = "highPopulation")]
    pub high_population: bool,
    #[serde(rename = "lowDetailStudents")]
    pub low_detail_students: i32,
    #[serde(rename = "particleCount")]
    pub particle_count: i32,
}

impl OptionSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            disable_bloom: option_globals::disable_bloom(),
            disable_far_animations: option_globals::disable_far_animations(),
            disable_outlines: option_globals::disable_outlines(),
            disable_post_aliasing: option_globals::disable_post_aliasing(),
            enable_shadows: option_globals::enable_shadows(),
            draw_distance: option_globals::draw_distance(),
            draw_distance_limit: option_globals::draw_distance_limit(),
            fog: option_globals::fog(),
            fps_index: option_globals::fps_index(),
            high_population: option_globals::high_population(),
            low_detail_students: option_globals::low_detail_students(),
            particle_count: option_globals::particle_count(),
        }
    }

    pub fn write_to_globals(&self) {
        option_globals::set_disable_bloom(self.disable_bloom);
        option_globals::set_disable_far_animations(self.disable_far_animations);
        option_globals::set_disable_outlines(self.disable_outlines);
        option_globals::set_disable_post_aliasing(self.disable_post_aliasing);
        option_globals::set_enable_shadows(self.enable_shadows);
        option_globals::set_draw_distance(self.draw_distance);
        option_globals::set_draw_distance_limit(self.draw_distance_limit);
        option_globals::set_fog(self.fog);
        option_globals::set_fps_index(self.fps_index);
        option_globals::set_high_population(self.high_population);
        option_globals::set_low_detail_students(self.low_detail_students);
        option_globals::set_particle_count(self.particle_count);
    }
}

// ---------------------------------------------------------------------------
// PlayerSaveData
// ---------------------------------------------------------------------------

/// Port of `PlayerSaveData`.
///
/// `speedBonus` is present in the XML because it is a public field of the
/// original class, but the shipped `ReadFromGlobals` / `WriteToGlobals` never
/// touch it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerSaveData {
    pub alerts: i32,
    pub enlightenment: i32,
    #[serde(rename = "enlightenmentBonus")]
    pub enlightenment_bonus: i32,
    pub headset: bool,
    pub kills: i32,
    pub numbness: i32,
    #[serde(rename = "numbnessBonus")]
    pub numbness_bonus: i32,
    #[serde(rename = "pantiesEquipped")]
    pub panties_equipped: i32,
    #[serde(rename = "pantyShots")]
    pub panty_shots: i32,
    pub photo: IntHashSet,
    #[serde(rename = "photoOnCorkboard")]
    pub photo_on_corkboard: IntHashSet,
    #[serde(rename = "photoPosition")]
    pub photo_position: IntAndVector2Dictionary,
    #[serde(rename = "photoRotation")]
    pub photo_rotation: IntAndFloatDictionary,
    pub reputation: f32,
    pub seduction: i32,
    #[serde(rename = "seductionBonus")]
    pub seduction_bonus: i32,
    #[serde(rename = "senpaiPhoto")]
    pub senpai_photo: IntHashSet,
    #[serde(rename = "senpaiShots")]
    pub senpai_shots: i32,
    #[serde(rename = "socialBonus")]
    pub social_bonus: i32,
    #[serde(rename = "speedBonus")]
    pub speed_bonus: i32,
    #[serde(rename = "stealthBonus")]
    pub stealth_bonus: i32,
    #[serde(rename = "studentFriend")]
    pub student_friend: IntHashSet,
    #[serde(rename = "studentPantyShot")]
    pub student_panty_shot: IntHashSet,
}

impl PlayerSaveData {
    pub fn read_from_globals() -> Self {
        let photo = player_globals::keys_of_photo()
            .into_iter()
            .filter(|&id| player_globals::get_photo(id))
            .collect();
        let photo_on_corkboard = player_globals::keys_of_photo_on_corkboard()
            .into_iter()
            .filter(|&id| player_globals::get_photo_on_corkboard(id))
            .collect();
        let photo_position = player_globals::keys_of_photo_position()
            .into_iter()
            .map(|id| (id, player_globals::get_photo_position(id)))
            .collect();
        let photo_rotation = player_globals::keys_of_photo_rotation()
            .into_iter()
            .map(|id| (id, player_globals::get_photo_rotation(id)))
            .collect();
        let senpai_photo = player_globals::keys_of_senpai_photo()
            .into_iter()
            .filter(|&id| player_globals::get_senpai_photo(id))
            .collect();
        let student_friend = player_globals::keys_of_student_friend()
            .into_iter()
            .filter(|&id| player_globals::get_student_friend(id))
            .collect();
        let student_panty_shot = player_globals::keys_of_student_panty_shot()
            .into_iter()
            .filter(|&id| player_globals::get_student_panty_shot(id))
            .collect();

        Self {
            alerts: player_globals::alerts(),
            enlightenment: player_globals::enlightenment(),
            enlightenment_bonus: player_globals::enlightenment_bonus(),
            headset: player_globals::headset(),
            kills: player_globals::kills(),
            numbness: player_globals::numbness(),
            numbness_bonus: player_globals::numbness_bonus(),
            panties_equipped: player_globals::panties_equipped(),
            panty_shots: player_globals::panty_shots(),
            photo: IntHashSet(photo),
            photo_on_corkboard: IntHashSet(photo_on_corkboard),
            photo_position: IntAndVector2Dictionary(photo_position),
            photo_rotation: IntAndFloatDictionary(photo_rotation),
            reputation: player_globals::reputation(),
            seduction: player_globals::seduction(),
            seduction_bonus: player_globals::seduction_bonus(),
            senpai_photo: IntHashSet(senpai_photo),
            senpai_shots: player_globals::senpai_shots(),
            social_bonus: player_globals::social_bonus(),
            // The original never reads `SpeedBonus`; keep the serialized field
            // at its CLR default.
            speed_bonus: 0,
            stealth_bonus: player_globals::stealth_bonus(),
            student_friend: IntHashSet(student_friend),
            student_panty_shot: IntHashSet(student_panty_shot),
        }
    }

    pub fn write_to_globals(&self) {
        player_globals::set_alerts(self.alerts);
        player_globals::set_enlightenment(self.enlightenment);
        player_globals::set_enlightenment_bonus(self.enlightenment_bonus);
        player_globals::set_headset(self.headset);
        player_globals::set_kills(self.kills);
        player_globals::set_numbness(self.numbness);
        player_globals::set_numbness_bonus(self.numbness_bonus);
        player_globals::set_panties_equipped(self.panties_equipped);
        player_globals::set_panty_shots(self.panty_shots);

        for &id in &self.photo.0 {
            player_globals::set_photo(id, true);
        }
        for &id in &self.photo_on_corkboard.0 {
            player_globals::set_photo_on_corkboard(id, true);
        }
        for (&id, &position) in &self.photo_position.0 {
            player_globals::set_photo_position(id, position);
        }
        for (&id, &rotation) in &self.photo_rotation.0 {
            player_globals::set_photo_rotation(id, rotation);
        }

        player_globals::set_reputation(self.reputation);
        player_globals::set_seduction(self.seduction);
        player_globals::set_seduction_bonus(self.seduction_bonus);

        for &id in &self.senpai_photo.0 {
            player_globals::set_senpai_photo(id, true);
        }

        player_globals::set_senpai_shots(self.senpai_shots);
        player_globals::set_social_bonus(self.social_bonus);
        // `speedBonus` is intentionally not restored (original quirk).
        player_globals::set_stealth_bonus(self.stealth_bonus);

        for &id in &self.student_friend.0 {
            player_globals::set_student_friend(id, true);
        }
        for &id in &self.student_panty_shot.0 {
            player_globals::set_student_panty_shot(id, true);
        }
    }
}

// ---------------------------------------------------------------------------
// PoseModeSaveData
// ---------------------------------------------------------------------------

/// Port of `PoseModeSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PoseModeSaveData {
    #[serde(rename = "posePosition")]
    pub pose_position: Vector3,
    #[serde(rename = "poseRotation")]
    pub pose_rotation: Vector3,
    #[serde(rename = "poseScale")]
    pub pose_scale: Vector3,
}

impl PoseModeSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            pose_position: pose_mode_globals::pose_position(),
            pose_rotation: pose_mode_globals::pose_rotation(),
            pose_scale: pose_mode_globals::pose_scale(),
        }
    }

    pub fn write_to_globals(&self) {
        pose_mode_globals::set_pose_position(self.pose_position);
        pose_mode_globals::set_pose_rotation(self.pose_rotation);
        pose_mode_globals::set_pose_scale(self.pose_scale);
    }
}

// ---------------------------------------------------------------------------
// SaveFileSaveData
// ---------------------------------------------------------------------------

/// Port of `SaveFileSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveFileSaveData {
    #[serde(rename = "currentSaveFile")]
    pub current_save_file: i32,
}

impl SaveFileSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            current_save_file: save_file_globals::current_save_file(),
        }
    }

    pub fn write_to_globals(&self) {
        save_file_globals::set_current_save_file(self.current_save_file);
    }
}

// ---------------------------------------------------------------------------
// SchemeSaveData
// ---------------------------------------------------------------------------

/// Port of `SchemeSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SchemeSaveData {
    #[serde(rename = "currentScheme")]
    pub current_scheme: i32,
    #[serde(rename = "darkSecret")]
    pub dark_secret: bool,
    #[serde(rename = "schemePreviousStage")]
    pub scheme_previous_stage: IntAndIntDictionary,
    #[serde(rename = "schemeStage")]
    pub scheme_stage: IntAndIntDictionary,
    #[serde(rename = "schemeStatus")]
    pub scheme_status: IntHashSet,
    #[serde(rename = "schemeUnlocked")]
    pub scheme_unlocked: IntHashSet,
    #[serde(rename = "servicePurchased")]
    pub service_purchased: IntHashSet,
}

impl SchemeSaveData {
    pub fn read_from_globals() -> Self {
        let scheme_previous_stage = scheme_globals::keys_of_scheme_previous_stage()
            .into_iter()
            .map(|id| (id, scheme_globals::get_scheme_previous_stage(id)))
            .collect();
        let scheme_stage = scheme_globals::keys_of_scheme_stage()
            .into_iter()
            .map(|id| (id, scheme_globals::get_scheme_stage(id)))
            .collect();
        let scheme_status = scheme_globals::keys_of_scheme_status()
            .into_iter()
            .filter(|&id| scheme_globals::get_scheme_status(id))
            .collect();
        let scheme_unlocked = scheme_globals::keys_of_scheme_unlocked()
            .into_iter()
            .filter(|&id| scheme_globals::get_scheme_unlocked(id))
            .collect();
        let service_purchased = scheme_globals::keys_of_service_purchased()
            .into_iter()
            .filter(|&id| scheme_globals::get_service_purchased(id))
            .collect();

        Self {
            current_scheme: scheme_globals::current_scheme(),
            // The original property is spelled `EmbarassingSecret`.
            dark_secret: scheme_globals::embarassing_secret(),
            scheme_previous_stage: IntAndIntDictionary(scheme_previous_stage),
            scheme_stage: IntAndIntDictionary(scheme_stage),
            scheme_status: IntHashSet(scheme_status),
            scheme_unlocked: IntHashSet(scheme_unlocked),
            service_purchased: IntHashSet(service_purchased),
        }
    }

    pub fn write_to_globals(&self) {
        scheme_globals::set_current_scheme(self.current_scheme);
        scheme_globals::set_embarassing_secret(self.dark_secret);

        for (&id, &value) in &self.scheme_previous_stage.0 {
            scheme_globals::set_scheme_previous_stage(id, value);
        }
        for (&id, &value) in &self.scheme_stage.0 {
            scheme_globals::set_scheme_stage(id, value);
        }
        for &id in &self.scheme_status.0 {
            scheme_globals::set_scheme_status(id, true);
        }
        for &id in &self.scheme_unlocked.0 {
            scheme_globals::set_scheme_unlocked(id, true);
        }
        for &id in &self.service_purchased.0 {
            scheme_globals::set_service_purchased(id, true);
        }
    }
}

// ---------------------------------------------------------------------------
// SchoolSaveData
// ---------------------------------------------------------------------------

/// Port of `SchoolSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SchoolSaveData {
    #[serde(rename = "demonActive")]
    pub demon_active: IntHashSet,
    #[serde(rename = "gardenGraveOccupied")]
    pub garden_grave_occupied: IntHashSet,
    #[serde(rename = "kidnapVictim")]
    pub kidnap_victim: i32,
    pub population: i32,
    #[serde(rename = "roofFence")]
    pub roof_fence: bool,
    #[serde(rename = "schoolAtmosphere")]
    pub school_atmosphere: f32,
    #[serde(rename = "schoolAtmosphereSet")]
    pub school_atmosphere_set: bool,
    pub scp: bool,
}

impl SchoolSaveData {
    pub fn read_from_globals() -> Self {
        let demon_active = school_globals::keys_of_demon_active()
            .into_iter()
            .filter(|&id| school_globals::get_demon_active(id))
            .collect();
        let garden_grave_occupied = school_globals::keys_of_garden_grave_occupied()
            .into_iter()
            .filter(|&id| school_globals::get_garden_grave_occupied(id))
            .collect();

        Self {
            demon_active: IntHashSet(demon_active),
            garden_grave_occupied: IntHashSet(garden_grave_occupied),
            kidnap_victim: school_globals::kidnap_victim(),
            population: school_globals::population(),
            roof_fence: school_globals::roof_fence(),
            school_atmosphere: school_globals::school_atmosphere(),
            school_atmosphere_set: school_globals::school_atmosphere_set(),
            scp: school_globals::scp(),
        }
    }

    pub fn write_to_globals(&self) {
        for &id in &self.demon_active.0 {
            school_globals::set_demon_active(id, true);
        }
        for &id in &self.garden_grave_occupied.0 {
            school_globals::set_garden_grave_occupied(id, true);
        }

        school_globals::set_kidnap_victim(self.kidnap_victim);
        school_globals::set_population(self.population);
        school_globals::set_roof_fence(self.roof_fence);
        school_globals::set_school_atmosphere(self.school_atmosphere);
        school_globals::set_school_atmosphere_set(self.school_atmosphere_set);
        school_globals::set_scp(self.scp);
    }
}

// ---------------------------------------------------------------------------
// SenpaiSaveData
// ---------------------------------------------------------------------------

/// Port of `SenpaiSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SenpaiSaveData {
    #[serde(rename = "customSenpai")]
    pub custom_senpai: bool,
    #[serde(rename = "senpaiEyeColor")]
    pub senpai_eye_color: String,
    #[serde(rename = "senpaiEyeWear")]
    pub senpai_eye_wear: i32,
    #[serde(rename = "senpaiFacialHair")]
    pub senpai_facial_hair: i32,
    #[serde(rename = "senpaiHairColor")]
    pub senpai_hair_color: String,
    #[serde(rename = "senpaiHairStyle")]
    pub senpai_hair_style: i32,
    #[serde(rename = "senpaiSkinColor")]
    pub senpai_skin_color: i32,
}

impl SenpaiSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            custom_senpai: senpai_globals::custom_senpai(),
            senpai_eye_color: senpai_globals::senpai_eye_color(),
            senpai_eye_wear: senpai_globals::senpai_eye_wear(),
            senpai_facial_hair: senpai_globals::senpai_facial_hair(),
            senpai_hair_color: senpai_globals::senpai_hair_color(),
            senpai_hair_style: senpai_globals::senpai_hair_style(),
            senpai_skin_color: senpai_globals::senpai_skin_color(),
        }
    }

    pub fn write_to_globals(&self) {
        senpai_globals::set_custom_senpai(self.custom_senpai);
        senpai_globals::set_senpai_eye_color(self.senpai_eye_color.as_str());
        senpai_globals::set_senpai_eye_wear(self.senpai_eye_wear);
        senpai_globals::set_senpai_facial_hair(self.senpai_facial_hair);
        senpai_globals::set_senpai_hair_color(self.senpai_hair_color.as_str());
        senpai_globals::set_senpai_hair_style(self.senpai_hair_style);
        senpai_globals::set_senpai_skin_color(self.senpai_skin_color);
    }
}

// ---------------------------------------------------------------------------
// StudentSaveData
// ---------------------------------------------------------------------------

/// Port of `StudentSaveData`.
///
/// `studentSlave` is a serialized public field that the original never reads
/// or writes.  `studentSanity` is read from the globals but not restored.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudentSaveData {
    #[serde(rename = "customSuitor")]
    pub custom_suitor: bool,
    #[serde(rename = "customSuitorAccessory")]
    pub custom_suitor_accessory: i32,
    #[serde(rename = "customSuitorBlonde")]
    pub custom_suitor_blonde: bool,
    #[serde(rename = "customSuitorEyewear")]
    pub custom_suitor_eyewear: i32,
    #[serde(rename = "customSuitorHair")]
    pub custom_suitor_hair: i32,
    #[serde(rename = "customSuitorJewelry")]
    pub custom_suitor_jewelry: i32,
    #[serde(rename = "customSuitorTan")]
    pub custom_suitor_tan: bool,
    #[serde(rename = "expelProgress")]
    pub expel_progress: i32,
    #[serde(rename = "femaleUniform")]
    pub female_uniform: i32,
    #[serde(rename = "maleUniform")]
    pub male_uniform: i32,
    #[serde(rename = "studentAccessory")]
    pub student_accessory: IntAndStringDictionary,
    #[serde(rename = "studentArrested")]
    pub student_arrested: IntHashSet,
    #[serde(rename = "studentBroken")]
    pub student_broken: IntHashSet,
    #[serde(rename = "studentBustSize")]
    pub student_bust_size: IntAndFloatDictionary,
    #[serde(rename = "studentColor")]
    pub student_color: IntAndColorDictionary,
    #[serde(rename = "studentDead")]
    pub student_dead: IntHashSet,
    #[serde(rename = "studentDying")]
    pub student_dying: IntHashSet,
    #[serde(rename = "studentExpelled")]
    pub student_expelled: IntHashSet,
    #[serde(rename = "studentExposed")]
    pub student_exposed: IntHashSet,
    #[serde(rename = "studentEyeColor")]
    pub student_eye_color: IntAndColorDictionary,
    #[serde(rename = "studentGrudge")]
    pub student_grudge: IntHashSet,
    #[serde(rename = "studentHairstyle")]
    pub student_hairstyle: IntAndStringDictionary,
    #[serde(rename = "studentKidnapped")]
    pub student_kidnapped: IntHashSet,
    #[serde(rename = "studentMissing")]
    pub student_missing: IntHashSet,
    #[serde(rename = "studentName")]
    pub student_name: IntAndStringDictionary,
    #[serde(rename = "studentPhotographed")]
    pub student_photographed: IntHashSet,
    #[serde(rename = "studentReplaced")]
    pub student_replaced: IntHashSet,
    #[serde(rename = "studentReputation")]
    pub student_reputation: IntAndIntDictionary,
    #[serde(rename = "studentSanity")]
    pub student_sanity: IntAndFloatDictionary,
    #[serde(rename = "studentSlave")]
    pub student_slave: IntHashSet,
}

impl StudentSaveData {
    pub fn read_from_globals() -> Self {
        let student_accessory = student_globals::keys_of_student_accessory()
            .into_iter()
            .map(|id| (id, student_globals::get_student_accessory(id)))
            .collect();
        let student_arrested = student_globals::keys_of_student_arrested()
            .into_iter()
            .filter(|&id| student_globals::get_student_arrested(id))
            .collect();
        let student_broken = student_globals::keys_of_student_broken()
            .into_iter()
            .filter(|&id| student_globals::get_student_broken(id))
            .collect();
        let student_bust_size = student_globals::keys_of_student_bust_size()
            .into_iter()
            .map(|id| (id, student_globals::get_student_bust_size(id)))
            .collect();
        let student_color = student_globals::keys_of_student_color()
            .into_iter()
            .map(|id| (id, student_globals::get_student_color(id)))
            .collect();
        let student_dead = student_globals::keys_of_student_dead()
            .into_iter()
            .filter(|&id| student_globals::get_student_dead(id))
            .collect();
        let student_dying = student_globals::keys_of_student_dying()
            .into_iter()
            .filter(|&id| student_globals::get_student_dying(id))
            .collect();
        let student_expelled = student_globals::keys_of_student_expelled()
            .into_iter()
            .filter(|&id| student_globals::get_student_expelled(id))
            .collect();
        let student_exposed = student_globals::keys_of_student_exposed()
            .into_iter()
            .filter(|&id| student_globals::get_student_exposed(id))
            .collect();
        let student_eye_color = student_globals::keys_of_student_eye_color()
            .into_iter()
            .map(|id| (id, student_globals::get_student_eye_color(id)))
            .collect();
        let student_grudge = student_globals::keys_of_student_grudge()
            .into_iter()
            .filter(|&id| student_globals::get_student_grudge(id))
            .collect();
        let student_hairstyle = student_globals::keys_of_student_hairstyle()
            .into_iter()
            .map(|id| (id, student_globals::get_student_hairstyle(id)))
            .collect();
        let student_kidnapped = student_globals::keys_of_student_kidnapped()
            .into_iter()
            .filter(|&id| student_globals::get_student_kidnapped(id))
            .collect();
        let student_missing = student_globals::keys_of_student_missing()
            .into_iter()
            .filter(|&id| student_globals::get_student_missing(id))
            .collect();
        let student_name = student_globals::keys_of_student_name()
            .into_iter()
            .map(|id| (id, student_globals::get_student_name(id)))
            .collect();
        let student_photographed = student_globals::keys_of_student_photographed()
            .into_iter()
            .filter(|&id| student_globals::get_student_photographed(id))
            .collect();
        let student_replaced = student_globals::keys_of_student_replaced()
            .into_iter()
            .filter(|&id| student_globals::get_student_replaced(id))
            .collect();
        let student_reputation = student_globals::keys_of_student_reputation()
            .into_iter()
            .map(|id| (id, student_globals::get_student_reputation(id)))
            .collect();
        let student_sanity = student_globals::keys_of_student_sanity()
            .into_iter()
            .map(|id| (id, student_globals::get_student_sanity(id) as f32))
            .collect();

        Self {
            custom_suitor: student_globals::custom_suitor(),
            custom_suitor_accessory: student_globals::custom_suitor_accessory(),
            custom_suitor_blonde: student_globals::custom_suitor_blonde(),
            custom_suitor_eyewear: student_globals::custom_suitor_eyewear(),
            custom_suitor_hair: student_globals::custom_suitor_hair(),
            custom_suitor_jewelry: student_globals::custom_suitor_jewelry(),
            custom_suitor_tan: student_globals::custom_suitor_tan(),
            expel_progress: student_globals::expel_progress(),
            female_uniform: student_globals::female_uniform(),
            male_uniform: student_globals::male_uniform(),
            student_accessory: IntAndStringDictionary(student_accessory),
            student_arrested: IntHashSet(student_arrested),
            student_broken: IntHashSet(student_broken),
            student_bust_size: IntAndFloatDictionary(student_bust_size),
            student_color: IntAndColorDictionary(student_color),
            student_dead: IntHashSet(student_dead),
            student_dying: IntHashSet(student_dying),
            student_expelled: IntHashSet(student_expelled),
            student_exposed: IntHashSet(student_exposed),
            student_eye_color: IntAndColorDictionary(student_eye_color),
            student_grudge: IntHashSet(student_grudge),
            student_hairstyle: IntAndStringDictionary(student_hairstyle),
            student_kidnapped: IntHashSet(student_kidnapped),
            student_missing: IntHashSet(student_missing),
            student_name: IntAndStringDictionary(student_name),
            student_photographed: IntHashSet(student_photographed),
            student_replaced: IntHashSet(student_replaced),
            student_reputation: IntAndIntDictionary(student_reputation),
            student_sanity: IntAndFloatDictionary(student_sanity),
            student_slave: IntHashSet::default(),
        }
    }

    pub fn write_to_globals(&self) {
        student_globals::set_custom_suitor(self.custom_suitor);
        student_globals::set_custom_suitor_accessory(self.custom_suitor_accessory);
        student_globals::set_custom_suitor_blonde(self.custom_suitor_blonde);
        student_globals::set_custom_suitor_eyewear(self.custom_suitor_eyewear);
        student_globals::set_custom_suitor_hair(self.custom_suitor_hair);
        student_globals::set_custom_suitor_jewelry(self.custom_suitor_jewelry);
        student_globals::set_custom_suitor_tan(self.custom_suitor_tan);
        student_globals::set_expel_progress(self.expel_progress);
        student_globals::set_female_uniform(self.female_uniform);
        student_globals::set_male_uniform(self.male_uniform);

        for (&id, value) in &self.student_accessory.0 {
            student_globals::set_student_accessory(id, value.as_str());
        }
        for &id in &self.student_arrested.0 {
            student_globals::set_student_arrested(id, true);
        }
        for &id in &self.student_broken.0 {
            student_globals::set_student_broken(id, true);
        }
        for (&id, &value) in &self.student_bust_size.0 {
            student_globals::set_student_bust_size(id, value);
        }
        for (&id, &value) in &self.student_color.0 {
            student_globals::set_student_color(id, value);
        }
        for &id in &self.student_dead.0 {
            student_globals::set_student_dead(id, true);
        }
        for &id in &self.student_dying.0 {
            student_globals::set_student_dying(id, true);
        }
        for &id in &self.student_expelled.0 {
            student_globals::set_student_expelled(id, true);
        }
        for &id in &self.student_exposed.0 {
            student_globals::set_student_exposed(id, true);
        }
        for (&id, &value) in &self.student_eye_color.0 {
            student_globals::set_student_eye_color(id, value);
        }
        for &id in &self.student_grudge.0 {
            student_globals::set_student_grudge(id, true);
        }
        for (&id, value) in &self.student_hairstyle.0 {
            student_globals::set_student_hairstyle(id, value.as_str());
        }
        for &id in &self.student_kidnapped.0 {
            student_globals::set_student_kidnapped(id, true);
        }
        for &id in &self.student_missing.0 {
            student_globals::set_student_missing(id, true);
        }
        for (&id, value) in &self.student_name.0 {
            student_globals::set_student_name(id, value.as_str());
        }
        for &id in &self.student_photographed.0 {
            student_globals::set_student_photographed(id, true);
        }
        for &id in &self.student_replaced.0 {
            student_globals::set_student_replaced(id, true);
        }
        for (&id, &value) in &self.student_reputation.0 {
            student_globals::set_student_reputation(id, value);
        }
        // `studentSanity` and `studentSlave` are intentionally not restored
        // (original quirks).
    }
}

// ---------------------------------------------------------------------------
// YanvaniaSaveData
// ---------------------------------------------------------------------------

/// Port of `YanvaniaSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct YanvaniaSaveData {
    #[serde(rename = "draculaDefeated")]
    pub dracula_defeated: bool,
    #[serde(rename = "midoriEasterEgg")]
    pub midori_easter_egg: bool,
}

impl YanvaniaSaveData {
    pub fn read_from_globals() -> Self {
        Self {
            dracula_defeated: yanvania_globals::dracula_defeated(),
            midori_easter_egg: yanvania_globals::midori_easter_egg(),
        }
    }

    pub fn write_to_globals(&self) {
        yanvania_globals::set_dracula_defeated(self.dracula_defeated);
        yanvania_globals::set_midori_easter_egg(self.midori_easter_egg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    fn fresh_profile() {
        prefs::reset();
        game_globals::set_profile(1);
    }

    #[test]
    fn class_data_round_trips_through_globals() {
        fresh_profile();
        class_globals::set_biology(5);
        class_globals::set_biology_bonus(2);
        class_globals::set_biology_grade(3);
        class_globals::set_psychology(7);

        let data = ClassSaveData::read_from_globals();
        assert_eq!(data.biology, 5);
        assert_eq!(data.biology_bonus, 2);
        assert_eq!(data.biology_grade, 3);
        assert_eq!(data.psychology, 7);

        fresh_profile();
        data.write_to_globals();

        assert_eq!(class_globals::biology(), 5);
        assert_eq!(class_globals::biology_bonus(), 2);
        assert_eq!(class_globals::biology_grade(), 3);
        assert_eq!(class_globals::psychology(), 7);
    }

    #[test]
    fn club_data_round_trips_through_globals() {
        fresh_profile();
        club_globals::set_club(ClubType::Cooking);
        club_globals::set_club_closed(ClubType::Drama, true);
        club_globals::set_club_kicked(ClubType::Art, true);
        club_globals::set_quit_club(ClubType::Sports, true);

        let data = ClubSaveData::read_from_globals();
        assert_eq!(data.club, ClubType::Cooking);
        assert!(data.club_closed.contains(&ClubType::Drama));
        assert!(data.club_kicked.contains(&ClubType::Art));
        assert!(data.quit_club.contains(&ClubType::Sports));

        fresh_profile();
        data.write_to_globals();

        assert_eq!(club_globals::club(), ClubType::Cooking);
        assert!(club_globals::get_club_closed(ClubType::Drama));
        assert!(club_globals::get_club_kicked(ClubType::Art));
        assert!(club_globals::get_quit_club(ClubType::Sports));
    }

    #[test]
    fn conversation_pair_set_round_trips_through_globals() {
        fresh_profile();
        conversation_globals::set_topic_discovered(7, true);
        conversation_globals::set_topic_learned_by_student(3, 9, true);

        let data = ConversationSaveData::read_from_globals();
        assert!(data.topic_discovered.contains(&7));
        assert!(data.topic_learned_by_student.contains(&(3, 9)));

        fresh_profile();
        data.write_to_globals();

        assert!(conversation_globals::get_topic_discovered(7));
        assert!(conversation_globals::get_topic_learned_by_student(3, 9));
    }

    #[test]
    fn date_data_converts_the_weekday_enum() {
        fresh_profile();
        date_globals::set_week(3);
        date_globals::set_weekday(DayOfWeek::Friday);

        let data = DateSaveData::read_from_globals();
        assert_eq!(data.week, 3);
        assert_eq!(data.weekday, DayOfWeek::Friday);

        fresh_profile();
        data.write_to_globals();

        assert_eq!(date_globals::week(), 3);
        assert_eq!(date_globals::weekday(), DayOfWeek::Friday);
    }

    #[test]
    fn player_collections_round_trip_and_speed_bonus_is_dead() {
        fresh_profile();
        player_globals::set_photo(4, true);
        player_globals::set_photo_on_corkboard(4, true);
        player_globals::set_photo_position(4, Vector2::new(1.5, 2.5));
        player_globals::set_photo_rotation(4, 45.0);
        player_globals::set_senpai_photo(8, true);
        player_globals::set_student_friend(2, true);
        player_globals::set_student_panty_shot(3, true);
        player_globals::set_speed_bonus(99);

        let data = PlayerSaveData::read_from_globals();
        assert!(data.photo.contains(&4));
        assert!(data.photo_on_corkboard.contains(&4));
        assert_eq!(data.photo_position.get(&4), Some(&Vector2::new(1.5, 2.5)));
        assert_eq!(data.photo_rotation.get(&4), Some(&45.0));
        assert!(data.senpai_photo.contains(&8));
        assert!(data.student_friend.contains(&2));
        assert!(data.student_panty_shot.contains(&3));
        assert_eq!(data.speed_bonus, 0);

        fresh_profile();
        data.write_to_globals();

        assert!(player_globals::get_photo(4));
        assert!(player_globals::get_photo_on_corkboard(4));
        assert_eq!(
            player_globals::get_photo_position(4),
            Vector2::new(1.5, 2.5)
        );
        assert_eq!(player_globals::get_photo_rotation(4), 45.0);
        assert!(player_globals::get_senpai_photo(8));
        assert!(player_globals::get_student_friend(2));
        assert!(player_globals::get_student_panty_shot(3));
        assert_eq!(player_globals::speed_bonus(), 0);
    }

    #[test]
    fn student_sanity_is_read_but_never_restored() {
        fresh_profile();
        student_globals::set_student_sanity(5, 42);

        let data = StudentSaveData::read_from_globals();
        assert_eq!(data.student_sanity.get(&5), Some(&42.0));
        assert!(data.student_slave.is_empty());

        fresh_profile();
        data.write_to_globals();

        assert_eq!(student_globals::get_student_sanity(5), 0);
    }

    #[test]
    fn scheme_dark_secret_uses_the_original_misspelling() {
        fresh_profile();
        scheme_globals::set_embarassing_secret(true);
        scheme_globals::set_current_scheme(4);

        let data = SchemeSaveData::read_from_globals();
        assert!(data.dark_secret);
        assert_eq!(data.current_scheme, 4);

        fresh_profile();
        data.write_to_globals();

        assert!(scheme_globals::embarassing_secret());
        assert_eq!(scheme_globals::current_scheme(), 4);
    }
}
