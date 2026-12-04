//! Engine-independent port of `SaveFile.cs` and `SaveLoadScript.cs`.
//!
//! `SaveFile` is the XML save-game container.  The original creates
//! `{persistentDataPath}/Saves/Save{index}/Save.txt` and serializes a
//! `SaveFileData` instance with `XmlSerializer`, using tabs for indentation.
//! The XML shape of the nested collections is the one produced by
//! `SerializableHashSet` / `SerializableDictionary` (see `save_data.rs`).
//!
//! `SaveLoadScript` is the newer per-student JSON side-channel: it writes
//! `{streamingAssetsPath}/SaveData/Profile_{profile}/Slot_{slot}/Student_{id}_Data.txt`
//! with `JsonUtility.ToJson` and mirrors the student transform into
//! `PlayerPrefs`.  The shipped `LoadData` reads the rotation with a different
//! key than `SaveData` writes (`Slot_` instead of `_Slot_`), so rotations do
//! not actually survive a round trip.  That quirk is reproduced here.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::globals::game_globals;
use crate::json_data::JsonDataError;
use crate::math::Vector3;
use crate::prefs;
use crate::save_data::{
    ApplicationSaveData, ClassSaveData, ClubSaveData, CollectibleSaveData, ConversationSaveData,
    DateSaveData, DatingSaveData, EventSaveData, GameSaveData, HomeSaveData, IntAndIntDictionary,
    IntHashSet, MissionModeSaveData, OptionSaveData, PlayerSaveData, PoseModeSaveData,
    SaveFileSaveData, SchemeSaveData, SchoolSaveData, SenpaiSaveData, StudentSaveData,
    YanvaniaSaveData,
};
use crate::task_save_data::TaskSaveData;

/// `SaveFile.SaveName`.
pub const SAVE_NAME: &str = "Save.txt";
/// `PlayerPrefs` key used by `SaveLoadScript.DetermineFilePath`.
pub const SAVE_SLOT_KEY: &str = "SaveSlot";

/// XML declaration written by `XmlWriter` (`UTF-8` with BOM in the original).
const XML_DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n";
const ROOT_TAG: &str = "<SaveFileData>";
const ROOT_TAG_WITH_NAMESPACES: &str = "<SaveFileData xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">";

#[derive(Debug)]
pub enum SaveFileError {
    Io(io::Error),
    Serialize(quick_xml::se::SeError),
    Deserialize(quick_xml::de::DeError),
}

impl fmt::Display for SaveFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Serialize(err) => write!(f, "XML serialization error: {err}"),
            Self::Deserialize(err) => write!(f, "XML deserialization error: {err}"),
        }
    }
}

impl std::error::Error for SaveFileError {}

impl From<io::Error> for SaveFileError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<quick_xml::se::SeError> for SaveFileError {
    fn from(value: quick_xml::se::SeError) -> Self {
        Self::Serialize(value)
    }
}

impl From<quick_xml::de::DeError> for SaveFileError {
    fn from(value: quick_xml::de::DeError) -> Self {
        Self::Deserialize(value)
    }
}

/// Unity's `Application.persistentDataPath` on Linux, with an override for
/// tests and for running against an existing installation.
pub fn default_saves_path() -> PathBuf {
    if let Some(path) = std::env::var_os("YANDERE_SAVES_PATH") {
        return PathBuf::from(path);
    }

    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(std::env::temp_dir);

    config
        .join("unity3d")
        .join("YandereDev")
        .join("YandereSimulator")
        .join("Saves")
}

/// Port of `SaveFileData`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SaveFileData {
    pub application_data: ApplicationSaveData,
    pub class_data: ClassSaveData,
    pub club_data: ClubSaveData,
    pub collectible_data: CollectibleSaveData,
    pub conversation_data: ConversationSaveData,
    pub date_data: DateSaveData,
    pub dating_data: DatingSaveData,
    pub event_data: EventSaveData,
    pub game_data: GameSaveData,
    pub home_data: HomeSaveData,
    pub mission_mode_data: MissionModeSaveData,
    pub option_data: OptionSaveData,
    pub player_data: PlayerSaveData,
    pub pose_mode_data: PoseModeSaveData,
    pub save_file_data: SaveFileSaveData,
    pub scheme_data: SchemeSaveData,
    pub school_data: SchoolSaveData,
    pub senpai_data: SenpaiSaveData,
    pub student_data: StudentSaveData,
    #[serde(with = "task_save_data_xml")]
    pub task_data: TaskSaveData,
    pub yanvania_data: YanvaniaSaveData,
}

/// XML adapter for the pre-existing `TaskSaveData` port, whose public fields
/// use `BTreeSet`/`BTreeMap` instead of the original serializable collections.
mod task_save_data_xml {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
    #[serde(default)]
    struct TaskSaveDataXml {
        #[serde(rename = "guitarPhoto")]
        guitar_photo: IntHashSet,
        #[serde(rename = "kittenPhoto")]
        kitten_photo: IntHashSet,
        #[serde(rename = "horudaPhoto")]
        horuda_photo: IntHashSet,
        #[serde(rename = "taskStatus")]
        task_status: IntAndIntDictionary,
    }

    impl From<&TaskSaveData> for TaskSaveDataXml {
        fn from(value: &TaskSaveData) -> Self {
            Self {
                guitar_photo: IntHashSet(value.guitar_photo.clone()),
                kitten_photo: IntHashSet(value.kitten_photo.clone()),
                horuda_photo: IntHashSet(value.horuda_photo.clone()),
                task_status: IntAndIntDictionary(value.task_status.clone()),
            }
        }
    }

    impl From<TaskSaveDataXml> for TaskSaveData {
        fn from(value: TaskSaveDataXml) -> Self {
            Self {
                guitar_photo: value.guitar_photo.into_inner(),
                kitten_photo: value.kitten_photo.into_inner(),
                horuda_photo: value.horuda_photo.into_inner(),
                task_status: value.task_status.into_inner(),
            }
        }
    }

    pub fn serialize<S: serde::Serializer>(
        value: &TaskSaveData,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        TaskSaveDataXml::from(value).serialize(serializer)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<TaskSaveData, D::Error> {
        Ok(TaskSaveDataXml::deserialize(deserializer)?.into())
    }
}

/// Port of `SaveFile`.
#[derive(Clone, Debug)]
pub struct SaveFile {
    pub data: SaveFileData,
    pub index: i32,
    /// Replacement for the static `SaveFile.SavesPath`; keeping it per
    /// instance makes the port testable without touching global state.
    pub saves_path: PathBuf,
}

impl SaveFile {
    /// `SaveFile(int index)` using Unity's persistent data path.
    pub fn new(index: i32) -> Self {
        Self::with_saves_path(default_saves_path(), index)
    }

    /// `SaveFile(SaveFileData data, int index)` using Unity's persistent data path.
    pub fn with_data(data: SaveFileData, index: i32) -> Self {
        Self {
            data,
            index,
            saves_path: default_saves_path(),
        }
    }

    /// Same as [`SaveFile::new`] but with an explicit `SavesPath`.
    pub fn with_saves_path(saves_path: impl Into<PathBuf>, index: i32) -> Self {
        Self {
            data: SaveFileData::default(),
            index,
            saves_path: saves_path.into(),
        }
    }

    /// `SaveFile.get_Data`.
    pub fn data(&self) -> &SaveFileData {
        &self.data
    }

    /// `SaveFile.GetSaveFolderPath(index)`.
    pub fn get_save_folder_path(&self, index: i32) -> PathBuf {
        self.saves_path.join(format!("Save{index}"))
    }

    /// `SaveFile.GetFullSaveFileName(index)`.
    pub fn get_full_save_file_name(&self, index: i32) -> PathBuf {
        self.get_save_folder_path(index).join(SAVE_NAME)
    }

    /// `SaveFile.get_SavesFolderExists`.
    pub fn saves_folder_exists(&self) -> bool {
        self.saves_path.is_dir()
    }

    /// `SaveFile.SaveFolderExists(index)`.
    pub fn save_folder_exists(&self, index: i32) -> bool {
        self.get_save_folder_path(index).is_dir()
    }

    /// `SaveFile.Exists(index)`.
    pub fn exists(&self, index: i32) -> bool {
        self.get_full_save_file_name(index).is_file()
    }

    /// `SaveFile.Save`.
    pub fn save(&self) -> Result<(), SaveFileError> {
        std::fs::create_dir_all(&self.saves_path)?;

        let folder = self.get_save_folder_path(self.index);
        std::fs::create_dir_all(&folder)?;

        let path = self.get_full_save_file_name(self.index);
        if !path.exists() {
            // Mirrors the original's `File.Create(path).Dispose()`.
            std::fs::File::create(&path)?;
        }

        let xml = self.to_xml()?;
        // `XmlWriter.Create(path, settings)` uses a UTF-8 BOM by default.
        std::fs::write(path, format!("\u{feff}{xml}"))?;
        Ok(())
    }

    /// `SaveFile.Load(int index)`.
    ///
    /// The original catches every exception and returns `null`; the port
    /// surfaces I/O and XML errors so callers can report corrupt saves.
    pub fn load(&self, index: i32) -> Result<Option<SaveFile>, SaveFileError> {
        let path = self.get_full_save_file_name(index);
        if !path.is_file() {
            return Ok(None);
        }

        let text = std::fs::read_to_string(path)?;
        let data = Self::data_from_xml(&text)?;
        Ok(Some(Self {
            data,
            index,
            saves_path: self.saves_path.clone(),
        }))
    }

    /// `SaveFile.Delete(int index)`.
    pub fn delete(&self, index: i32) -> io::Result<()> {
        std::fs::remove_file(self.get_full_save_file_name(index))
    }

    /// `SaveFile.ReadFromGlobals`.
    pub fn read_from_globals(&mut self) {
        self.data = SaveFileData {
            application_data: ApplicationSaveData::read_from_globals(),
            class_data: ClassSaveData::read_from_globals(),
            club_data: ClubSaveData::read_from_globals(),
            collectible_data: CollectibleSaveData::read_from_globals(),
            conversation_data: ConversationSaveData::read_from_globals(),
            date_data: DateSaveData::read_from_globals(),
            dating_data: DatingSaveData::read_from_globals(),
            event_data: EventSaveData::read_from_globals(),
            game_data: GameSaveData::read_from_globals(),
            home_data: HomeSaveData::read_from_globals(),
            mission_mode_data: MissionModeSaveData::read_from_globals(),
            option_data: OptionSaveData::read_from_globals(),
            player_data: PlayerSaveData::read_from_globals(),
            pose_mode_data: PoseModeSaveData::read_from_globals(),
            save_file_data: SaveFileSaveData::read_from_globals(),
            scheme_data: SchemeSaveData::read_from_globals(),
            school_data: SchoolSaveData::read_from_globals(),
            senpai_data: SenpaiSaveData::read_from_globals(),
            student_data: StudentSaveData::read_from_globals(),
            task_data: TaskSaveData::read_from_globals(),
            yanvania_data: YanvaniaSaveData::read_from_globals(),
        };
    }

    /// `SaveFile.WriteToGlobals`.
    pub fn write_to_globals(&self) {
        self.data.application_data.write_to_globals();
        self.data.class_data.write_to_globals();
        self.data.club_data.write_to_globals();
        self.data.collectible_data.write_to_globals();
        self.data.conversation_data.write_to_globals();
        self.data.date_data.write_to_globals();
        self.data.dating_data.write_to_globals();
        self.data.event_data.write_to_globals();
        self.data.game_data.write_to_globals();
        self.data.home_data.write_to_globals();
        self.data.mission_mode_data.write_to_globals();
        self.data.option_data.write_to_globals();
        self.data.player_data.write_to_globals();
        self.data.pose_mode_data.write_to_globals();
        self.data.save_file_data.write_to_globals();
        self.data.scheme_data.write_to_globals();
        self.data.school_data.write_to_globals();
        self.data.senpai_data.write_to_globals();
        self.data.student_data.write_to_globals();
        self.data.task_data.write_to_globals();
        self.data.yanvania_data.write_to_globals();
    }

    /// Serializes `data` the way `XmlSerializer` does (declaration,
    /// namespaces and tab indentation).
    pub fn to_xml(&self) -> Result<String, SaveFileError> {
        let mut body = String::new();
        let mut serializer = quick_xml::se::Serializer::new(&mut body);
        serializer.indent('\t', 1);
        self.data.serialize(serializer)?;

        let body = body.replacen(ROOT_TAG, ROOT_TAG_WITH_NAMESPACES, 1);
        Ok(format!("{XML_DECLARATION}{body}"))
    }

    /// Parses a save file, tolerating the UTF-8 BOM written by `XmlWriter`.
    pub fn data_from_xml(text: &str) -> Result<SaveFileData, SaveFileError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        Ok(quick_xml::de::from_str(text)?)
    }
}

/// Transform values restored by `SaveLoadScript.LoadData`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavedStudentTransform {
    pub position: Vector3,
    pub euler_angles: Vector3,
}

/// Port of `SaveLoadScript`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveLoadScript {
    pub student_id: i32,
    pub serialized_data: String,
    pub save_file_path: PathBuf,
    pub save_profile: i32,
    pub save_slot: i32,
}

impl SaveLoadScript {
    pub fn new(student_id: i32) -> Self {
        Self {
            student_id,
            ..Self::default()
        }
    }

    /// `SaveLoadScript.DetermineFilePath`.
    pub fn determine_file_path(&mut self, streaming_assets: impl AsRef<Path>) {
        self.save_profile = game_globals::profile();
        self.save_slot = prefs::get_int(SAVE_SLOT_KEY);
        self.save_file_path = streaming_assets
            .as_ref()
            .join("SaveData")
            .join(format!("Profile_{}", self.save_profile))
            .join(format!("Slot_{}", self.save_slot))
            .join(format!("Student_{}_Data.txt", self.student_id));
    }

    /// PlayerPrefs key used by `SaveData` for both position and rotation.
    fn save_key_prefix(&self) -> String {
        format!(
            "Profile_{}_Slot_{}Student_{}",
            self.save_profile, self.save_slot, self.student_id
        )
    }

    /// PlayerPrefs key used by `LoadData` for the rotation.  The original
    /// omits the underscore before `Slot_`, so the value written by
    /// `SaveData` is never found here.
    fn load_rotation_key_prefix(&self) -> String {
        format!(
            "Profile_{}Slot_{}Student_{}",
            self.save_profile, self.save_slot, self.student_id
        )
    }

    /// `SaveLoadScript.SaveData`.
    ///
    /// `student` is serialized with `serde_json`; callers that need the exact
    /// Unity `JsonUtility` shape should pass a dedicated serializable view.
    pub fn save_data<T: Serialize + ?Sized>(
        &mut self,
        streaming_assets: impl AsRef<Path>,
        student: &T,
        position: Vector3,
        euler_angles: Vector3,
    ) -> Result<(), JsonDataError> {
        self.determine_file_path(streaming_assets);
        self.serialized_data = serde_json::to_string(student)?;
        std::fs::write(&self.save_file_path, &self.serialized_data)?;

        let prefix = self.save_key_prefix();
        prefs::set_float(&format!("{prefix}_posX"), position.x);
        prefs::set_float(&format!("{prefix}_posY"), position.y);
        prefs::set_float(&format!("{prefix}_posZ"), position.z);
        prefs::set_float(&format!("{prefix}_rotX"), euler_angles.x);
        prefs::set_float(&format!("{prefix}_rotY"), euler_angles.y);
        prefs::set_float(&format!("{prefix}_rotZ"), euler_angles.z);
        Ok(())
    }

    /// `SaveLoadScript.LoadData`.
    ///
    /// Returns `Ok(None)` when the JSON file is missing (the original simply
    /// returns in that case).  Otherwise the JSON is merged into `student`
    /// like `JsonUtility.FromJsonOverwrite` and the stored transform is
    /// returned for the engine layer to apply.
    pub fn load_data<T>(
        &mut self,
        streaming_assets: impl AsRef<Path>,
        student: &mut T,
    ) -> Result<Option<SavedStudentTransform>, JsonDataError>
    where
        T: Serialize + DeserializeOwned,
    {
        self.determine_file_path(streaming_assets);
        if !self.save_file_path.is_file() {
            return Ok(None);
        }

        let position_prefix = self.save_key_prefix();
        let position = Vector3::new(
            prefs::get_float(&format!("{position_prefix}_posX")),
            prefs::get_float(&format!("{position_prefix}_posY")),
            prefs::get_float(&format!("{position_prefix}_posZ")),
        );

        let rotation_prefix = self.load_rotation_key_prefix();
        let euler_angles = Vector3::new(
            prefs::get_float(&format!("{rotation_prefix}_rotX")),
            prefs::get_float(&format!("{rotation_prefix}_rotY")),
            prefs::get_float(&format!("{rotation_prefix}_rotZ")),
        );

        let text = std::fs::read_to_string(&self.save_file_path)?;
        let patch: serde_json::Value = serde_json::from_str(&text)?;
        let mut value = serde_json::to_value(&*student)?;
        merge_json(&mut value, patch);
        *student = serde_json::from_value(value)?;

        Ok(Some(SavedStudentTransform {
            position,
            euler_angles,
        }))
    }
}

/// Recursive merge used to approximate `JsonUtility.FromJsonOverwrite`.
fn merge_json(target: &mut serde_json::Value, patch: serde_json::Value) {
    match (target, patch) {
        (serde_json::Value::Object(target), serde_json::Value::Object(patch)) => {
            for (key, value) in patch {
                match target.get_mut(&key) {
                    Some(existing) => merge_json(existing, value),
                    None => {
                        target.insert(key, value);
                    }
                }
            }
        }
        (target, patch) => *target = patch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date_and_time::DayOfWeek;
    use crate::enums::ClubType;
    use crate::globals::{
        club_globals, date_globals, game_globals, player_globals, school_globals,
    };
    use crate::math::Vector2;
    use crate::prefs;
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "yandere_save_test_{}_{}_{}",
            std::process::id(),
            label,
            id
        ))
    }

    fn sample_data() -> SaveFileData {
        let mut data = SaveFileData::default();
        data.application_data.version_number = 1.5;
        data.class_data.biology = 10;
        data.class_data.psychology_grade = 2;
        data.club_data.club = ClubType::Cooking;
        data.club_data.club_closed.insert(ClubType::Drama);
        data.collectible_data.tape_collected.insert(7);
        data.conversation_data.topic_discovered.insert(3);
        data.conversation_data
            .topic_learned_by_student
            .insert((4, 9));
        data.date_data.week = 2;
        data.date_data.weekday = DayOfWeek::Friday;
        data.dating_data.affection = 12.5;
        data.dating_data.suitor_trait.insert(5, 3);
        data.event_data.living_room = true;
        data.game_data.paranormal = true;
        data.home_data.night = true;
        data.mission_mode_data.mission_condition.insert(2, 4);
        data.mission_mode_data.mission_target_name = "Osana".into();
        data.option_data.fps_index = 2;
        data.player_data.photo.insert(4);
        data.player_data
            .photo_position
            .insert(4, Vector2::new(1.5, 2.5));
        data.player_data.photo_rotation.insert(4, 45.0);
        data.pose_mode_data.pose_position = Vector3::new(1.0, 2.0, 3.0);
        data.save_file_data.current_save_file = 2;
        data.scheme_data.scheme_stage.insert(1, 3);
        data.school_data.demon_active.insert(6);
        data.senpai_data.senpai_eye_color = "Black".into();
        data.student_data.student_name.insert(1, "Osana".into());
        data.student_data
            .student_color
            .insert(1, crate::math::Color::new(0.1, 0.2, 0.3, 1.0));
        data.task_data.guitar_photo.insert(8);
        data.task_data.task_status.insert(2, 1);
        data.yanvania_data.dracula_defeated = true;
        data
    }

    #[test]
    fn xml_uses_the_original_collection_and_enum_shapes() {
        let file = SaveFile::with_saves_path(temp_dir("xml"), 0);
        let mut file = SaveFile {
            data: sample_data(),
            ..file
        };
        file.index = 0;

        let xml = file.to_xml().unwrap();

        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n"));
        assert!(xml.contains("<SaveFileData xmlns:xsi="));
        assert!(xml.contains("<club>Cooking</club>"));
        assert!(xml.contains("<weekday>Friday</weekday>"));
        assert!(xml.contains(
            "<photo>\n\t\t\t<Element>\n\t\t\t\t<int>4</int>\n\t\t\t</Element>\n\t\t</photo>"
        ));
        assert!(xml.contains(
            "<photoPosition>\n\t\t\t<Item>\n\t\t\t\t<Key>\n\t\t\t\t\t<int>4</int>\n\t\t\t\t</Key>"
        ));
        assert!(xml.contains(
            "<topicLearnedByStudent>\n\t\t\t<Element>\n\t\t\t\t<SerializablePairOfInt32Int32>"
        ));
        assert!(xml.contains("<taskStatus>"));
        assert!(xml.contains("<int>2</int>"));
    }

    #[test]
    fn xml_round_trip_preserves_every_save_data_section() {
        let file = SaveFile {
            data: sample_data(),
            index: 0,
            saves_path: temp_dir("roundtrip"),
        };

        let xml = file.to_xml().unwrap();
        let parsed = SaveFile::data_from_xml(&xml).unwrap();

        assert_eq!(parsed, file.data);
    }

    #[test]
    fn parses_an_original_style_document_with_declaration_and_bom() {
        let original = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<SaveFileData xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">\n\
\t<applicationData>\n\t\t<versionNumber>1.5</versionNumber>\n\t</applicationData>\n\
\t<classData>\n\t\t<biology>10</biology>\n\t</classData>\n\
\t<clubData>\n\t\t<club>Cooking</club>\n\t\t<clubClosed>\n\t\t\t<Element>\n\t\t\t\t<ClubType>Drama</ClubType>\n\t\t\t</Element>\n\t\t</clubClosed>\n\t\t<clubKicked />\n\t\t<quitClub />\n\t</clubData>\n\
\t<dateData>\n\t\t<week>2</week>\n\t\t<weekday>Friday</weekday>\n\t</dateData>\n\
\t<playerData>\n\t\t<photo>\n\t\t\t<Element>\n\t\t\t\t<int>4</int>\n\t\t\t</Element>\n\t\t</photo>\n\t</playerData>\n\
\t<taskData>\n\t\t<guitarPhoto>\n\t\t\t<Element>\n\t\t\t\t<int>8</int>\n\t\t\t</Element>\n\t\t</guitarPhoto>\n\t\t<kittenPhoto />\n\t\t<horudaPhoto />\n\t\t<taskStatus>\n\t\t\t<Item>\n\t\t\t\t<Key>\n\t\t\t\t\t<int>2</int>\n\t\t\t\t</Key>\n\t\t\t\t<Value>\n\t\t\t\t\t<int>1</int>\n\t\t\t\t</Value>\n\t\t\t</Item>\n\t\t</taskStatus>\n\t</taskData>\n\
</SaveFileData>";

        let parsed = SaveFile::data_from_xml(original).unwrap();

        assert_eq!(parsed.application_data.version_number, 1.5);
        assert_eq!(parsed.class_data.biology, 10);
        assert_eq!(parsed.club_data.club, ClubType::Cooking);
        assert!(parsed.club_data.club_closed.contains(&ClubType::Drama));
        assert!(parsed.club_data.club_kicked.is_empty());
        assert_eq!(parsed.date_data.weekday, DayOfWeek::Friday);
        assert!(parsed.player_data.photo.contains(&4));
        assert!(parsed.task_data.guitar_photo.contains(&8));
        assert_eq!(parsed.task_data.task_status.get(&2), Some(&1));
    }

    #[test]
    fn save_load_and_delete_use_the_original_folder_layout() {
        let base = temp_dir("files");
        let mut file = SaveFile::with_saves_path(&base, 2);
        file.data = sample_data();

        assert!(!file.saves_folder_exists());
        assert!(!file.save_folder_exists(2));
        assert!(!file.exists(2));

        file.save().unwrap();

        assert!(base.is_dir());
        assert!(base.join("Save2").is_dir());
        assert!(base.join("Save2").join(SAVE_NAME).is_file());
        assert!(file.saves_folder_exists());
        assert!(file.save_folder_exists(2));
        assert!(file.exists(2));

        let loaded = file.load(2).unwrap().expect("save file");
        assert_eq!(loaded.data, file.data);
        assert_eq!(loaded.index, 2);

        file.delete(2).unwrap();
        assert!(!file.exists(2));
        assert!(file.load(2).unwrap().is_none());

        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn read_from_globals_collects_every_section() {
        prefs::reset();
        game_globals::set_profile(1);
        club_globals::set_club(ClubType::Art);
        date_globals::set_week(4);
        date_globals::set_weekday(DayOfWeek::Monday);
        player_globals::set_photo(3, true);
        school_globals::set_population(11);

        let mut file = SaveFile::with_saves_path(temp_dir("globals"), 0);
        file.read_from_globals();

        assert_eq!(file.data.club_data.club, ClubType::Art);
        assert_eq!(file.data.date_data.week, 4);
        assert_eq!(file.data.date_data.weekday, DayOfWeek::Monday);
        assert!(file.data.player_data.photo.contains(&3));
        assert_eq!(file.data.school_data.population, 11);
    }

    #[test]
    fn save_load_script_uses_the_original_paths_and_transform_keys() {
        prefs::reset();
        game_globals::set_profile(3);
        prefs::set_int(SAVE_SLOT_KEY, 1);

        let assets = temp_dir("assets");
        let mut script = SaveLoadScript::new(7);
        script.determine_file_path(&assets);

        assert_eq!(script.save_profile, 3);
        assert_eq!(script.save_slot, 1);
        assert_eq!(
            script.save_file_path,
            assets
                .join("SaveData")
                .join("Profile_3")
                .join("Slot_1")
                .join("Student_7_Data.txt")
        );
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct StudentView {
        #[serde(rename = "Name")]
        name: String,
        #[serde(rename = "Reputation")]
        reputation: f32,
    }

    #[test]
    fn save_load_script_writes_json_and_restores_position_but_not_rotation() {
        prefs::reset();
        game_globals::set_profile(3);
        prefs::set_int(SAVE_SLOT_KEY, 1);

        let assets = temp_dir("script");
        std::fs::create_dir_all(assets.join("SaveData").join("Profile_3").join("Slot_1")).unwrap();

        let mut script = SaveLoadScript::new(7);
        let student = StudentView {
            name: "Osana".into(),
            reputation: 12.5,
        };

        script
            .save_data(
                &assets,
                &student,
                Vector3::new(1.0, 2.0, 3.0),
                Vector3::new(10.0, 20.0, 30.0),
            )
            .unwrap();

        let json = std::fs::read_to_string(&script.save_file_path).unwrap();
        assert!(json.contains("\"Name\":\"Osana\""));

        // The rotation keys written by SaveData are not the ones LoadData
        // reads, exactly like the original.
        assert_eq!(prefs::get_float("Profile_3_Slot_1Student_7_rotX"), 10.0);
        assert_eq!(prefs::get_float("Profile_3Slot_1Student_7_rotX"), 0.0);

        let mut loaded = StudentView {
            name: String::new(),
            reputation: 0.0,
        };
        let transform = script.load_data(&assets, &mut loaded).unwrap().unwrap();

        assert_eq!(loaded.name, "Osana");
        assert_eq!(loaded.reputation, 12.5);
        assert_eq!(transform.position, Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(transform.euler_angles, Vector3::zero());

        std::fs::remove_dir_all(assets).unwrap();
    }
}
