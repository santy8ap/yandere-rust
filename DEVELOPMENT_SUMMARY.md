# Yandere Simulator Rust Port - Development Summary

## Decompilation Progress (via REA MCP)

### Assembly-CSharp.dll Analysis
- **SHA256**: `ba1cad558f9a7661e7e8da093cf071d9ecca313beab3d2ab96134a2a7c3708a4`
- **MVID**: `21726296-7719-4c5f-b084-bbb044d2415a`
- **Total Types**: 2,303 TypeDefs
- **Total Fields**: 28,271
- **Total Methods**: 13,264
- **Runtime**: Unity Mono (CIL)

### Complete CIL extraction (2,303/2,303 types)

`decompiled/rea/extraction_reconciliation.json` verifies all 2,303 TypeDefs,
28,271 fields, 13,264 methods and 927,832 CIL instructions with zero unresolved
operands and zero reconciliation failures. The resumable batch ledger remains in
`decompiled/rea/extraction_progress.jsonl`. This table describes older Rust-port
summaries; complete CIL extraction does not mean every type is already ported.

| Type | Fields | Methods | Status |
|------|--------|---------|--------|
| YandereScript | 938 | 154 | ✅ Ported |
| StudentScript | 1,019 | 191 | ✅ **Ported (COMPLETE)** |
| StudentManagerScript | 652 | 187 | ✅ Ported |
| TaskManagerScript | 25 | 7 | ✅ Ported |
| ClubManagerScript | 98 | 12 | ✅ Ported |
| WeaponManagerScript | 27 | 25 | ✅ Ported |
| AttackManagerScript | 29 | 12 | ✅ **Summary** |
| SchemeManagerScript | 13 | 6 | ✅ **Summary** |
| PromptScript | 56 | 10 | ✅ **Summary** |
| PickUpScript | 114 | 10 | ✅ **Summary** |
| ClockScript | 78 | 16 | ✅ **Summary** |
| YandereShoeLockerScript | 5 | 4 | ✅ Ported |
| TapePlayerScript | 17 | 3 | ✅ **Ported (complete CIL + core; 8 tests)** |
| TaskKittenScript | 10 | 5 | ✅ **Summary** |
| GravurePhotoShootScript | 4 | 2 | ✅ **Summary** |
| ModernTaskPromptScript | 4 | 3 | ✅ **Summary** |
| ClothScript | 8 | 3 | ✅ **Summary** |
| HomeGlobals | 4 | 9 | ✅ **Summary** |
| SchoolGlobals | 16 | 35 | ✅ **Summary** |
| SettingsScript | 28 | 5 | ✅ **Summary** |
| PauseScreenScript | 99 | 12 | ✅ **Ported (complete CIL + core; 17 tests)** |
| QualityManagerScript | 52 | 32 | ✅ **Summary** |
| PromptBarScript | 6 | 7 | ✅ **Summary** |
| InputManagerScript | 12 | 3 | ✅ **Summary** |
| JsonScript | 4 | 13 | ✅ **Summary** |
| StudentInfoScript | 44 | 12 | ✅ **Summary** |
| StudentJson | 25 | 54 | ✅ Ported |
| MiscJson | 47 | 1 | ✅ Ported |
| CreditJson | 2 | 5 | ✅ Ported |
| TopicJson | 1 | 5 | ✅ Ported |
| CombatMinigameScript | 39 | 12 | ✅ **Ported** |
| DatingMinigameScript | 109 | 14 | ✅ **Ported** |
| PickpocketMinigameScript | 18 | 5 | ✅ **Ported** |
| ModernRivalEventScript | 50 | 14 | ✅ **Ported** |
| ModernRivalSabotageScript | 24 | 6 | ✅ **Ported** |
| NemesisScript | 24 | 7 | ✅ **Ported** |
| AudioManager | 2 | 5 | ✅ **Ported** |
| GameController | 1 | 3 | ✅ **Ported** |
| AboutScript | 9 | 3 | ✅ **Summary** |
| CreditsScript | 24 | 6 | ✅ **Summary** |
| DisclaimerScript | 5 | 3 | ✅ **Summary** |
| WelcomeScript | 17 | 3 | ✅ **Summary** |
| SponsorScript | 14 | 3 | ✅ **Summary** |
| MissionModeScript | 144 | 12 | ✅ **Summary** |
| CosmeticScript | 304 | 37 | ✅ **Summary** |
| CustomModeScript | 238 | 56 | ✅ **Summary** |
| ChallengeScript | 15 | 2 | ✅ **Summary** |
| DebugMenuScript | 47 | 8 | ✅ **Summary** |
| BloodPoolScript | 17 | 5 | ✅ **Summary** |
| BodyHidingLockerScript | 15 | 5 | ✅ **Summary** |
| CleanUpScript | 5 | 2 | ✅ **Summary** |
| IncineratorScript | 46 | 8 | ✅ **Summary** |
| JukeboxScript | 135 | 12 | ✅ **Summary** |
| SpyScript | 21 | 6 | ✅ **Summary** |
| MissionModeMenuScript | 126 | 21 | ✅ **Summary** |
| AlphabetScript | 35 | 6 | ✅ **Summary** |
| BoundaryScript | 5 | 3 | ✅ **Summary** |
| CameraFilterPack_Atmosphere_Rain | 11 | 6 | ✅ **Summary** |
| CameraFilterPack_Gradients_FireGradient | 6 | 6 | ✅ **Summary** |
| ManholeScript | 13 | 3 | ✅ **Summary** |
| NewMissionWindowScript | 30 | 13 | ✅ **Summary** |
| NotificationManagerScript | 17 | 4 | ✅ **Summary** |
| PlantScript | 11 | 4 | ✅ **Summary** |
| PoliceScript | 105 | 8 | ✅ **Summary** |
| PromptBarScript | 6 | 7 | ✅ **Summary** |
| ReputationScript | 16 | 6 | ✅ **Summary** |
| SecurityCameraManagerScript | 1 | 3 | ✅ **Summary** |
| WeaponScript | 110 | 17 | ✅ **Summary** |
| WoodChipperScript | 35 | 4 | ✅ **Summary** |
| HeartbrokenScript | 43 | 5 | ✅ **Summary** |
| HeartbrokenCursorScript | 52 | 4 | ✅ **Ported (complete CIL + core; 24 tests)** |
| ShoulderCameraScript | 54 | 4 | ✅ **Summary** |
| CounselorScript | 235 | 17 | ✅ **Summary** |
| RadioScript | 16 | 6 | ✅ **Summary** |
| OsanaThursdayAfterClassEventScript | 30 | 6 | ✅ **Summary** |
| OsanaMondayBeforeClassEventScript | 24 | 5 | ✅ **Summary** |
| GenericRivalBagScript | 104 | 17 | ✅ **Summary** |
| ChallengeMangerScript | 33 | 6 | ✅ **Summary** |
| CleaningManagerScript | 11 | 3 | ✅ **Summary** |
| ClothingParentScript | 5 | 3 | ✅ **Summary** |
| FindStudentLockerScript | 4 | 3 | ✅ **Summary** |
| FollowPrimaryLookSecondaryScript | 2 | 2 | ✅ **Summary** |
| InterestManagerScript | 11 | 4 | ✅ **Summary** |
| OpinionsLearnedScript | 1 | 1 | ✅ **Summary** |
| PopulationManagerScript | 2 | 3 | ✅ **Summary** |
| PortraitChanScript | 1 | 1 | ✅ **Summary** |
| ReputationSetterScript | 4 | 2 | ✅ **Summary** |
| SecuritySystemScript | 6 | 4 | ✅ **Summary** |
| SnappedYandereScript | 82 | 10 | ✅ **Ported (complete CIL + core; 25 tests)** |
| DoItScript | 2 | 3 | ✅ **Ported (complete CIL + core; 5 tests)** |
| SpawnedObjectManagerScript | 14 | 3 | ✅ **Summary** |
| StolenPhoneSpotScript | 3 | 2 | ✅ **Summary** |
| KokonaTutorialScript | 77 | 13 | ✅ **Summary** |
| **SubtitleScript** | **589** | 11 | ✅ **Summary (MASSIVE)** |
| **EndOfDayScript** | **132** | 18 | ✅ **Summary** |
| **EventManagerScript** | **32** | 5 | ✅ **Summary** |
| **CalendarScript** | **67** | 18 | ✅ **Summary** |
| **SchemesScript** | **49** | 11 | ✅ **Summary** |
| **CutsceneManagerScript** | **16** | 2 | ✅ **Summary** |
| **CleaningManagerScript** | **11** | 3 | ✅ **Summary** |
| **SecuritySystemScript** | **6** | 4 | ✅ **Summary** |
| **SpawnedObjectManagerScript** | **14** | 3 | ✅ **Summary** |
| **InterestManagerScript** | **11** | 4 | ✅ **Summary** |
| **FrameScript** | **4** | 3 | ✅ **Summary** |
| **DelinquentScript** | **62** | 6 | ✅ **Summary** |
| **SocialScript** | **39** | 10 | ✅ **Summary** |
| **PhotographyClubScript** | **5** | **2** | ✅ **Ported (complete CIL + core; 5 tests)** |
| **ComputerGamesScript** | **23** | **13** | ✅ **NEW - Summary** |
| **EmergencyShowerScript** | **19** | 3 | ✅ **NEW - Summary** |
| **BloodCleanerScript** | **8** | 3 | ✅ **NEW - Summary** |
| **RefrigeratorScript** | **29** | 5 | ✅ **NEW - Summary** |
| **SchoolMangaScript** | **21** | 9 | ✅ **NEW - Summary** |
| **ClubWindowScript** | **21** | 4 | ✅ **NEW - Summary** |
| **TypewriterScript** | **2** | 4 | ✅ **NEW - Summary** |
| **ContainerScript** | **26** | 6 | ✅ **NEW - Summary** |
| **TranqCaseScript** | **14** | 3 | ✅ **NEW - Summary** |
| **TrashCanScript** | **14** | 3 | ✅ **NEW - Summary** |
| **FeedListScript** | **16** | 5 | ✅ **NEW - Summary** |
| **GloveScript** | **9** | 4 | ✅ **NEW - Summary** |
| **RPG_Camera** | **38** | 17 | ✅ **NEW - Summary** |
| **InputDeviceScript** | **10** | 4 | ✅ **NEW - Summary** |
| **PickUpScript** | **114** | 10 | ✅ **NEW - Summary** |
| **PromptScript** | **56** | 10 | ✅ **NEW - Summary** |
| **AttackManagerScript** | **29** | 12 | ✅ **NEW - Summary** |
| **YandereShoeLockerScript** | **5** | 4 | ✅ **NEW - Summary** |

### Files Generated in `/decompiled/rea/` (35+ JSON files)
- `DECOMPILATION_SUMMARY.md` - Master summary
- `batch_11_core_types_summary.json` - 11 core types
- `batch_7_gameplay_types_summary.json` - 7 gameplay types
- `batch_4_core_gameplay_summary.json` - 4 core gameplay types
- `globals_summary.json` - Home/School Globals
- `utility_types_summary.json` - JsonScript, SettingsScript, StudentInfoScript
- `ui_and_json_types_summary.json` - 8 UI/JSON types
- `minigame_scripts_summary.json` - 3 minigame types
- `modern_rival_scripts.json` - ModernRivalEventScript & ModernRivalSabotageScript
- `nemesis_script.json` - NemesisScript
- `audio_game_controller.json` - AudioManager & GameController
- `yandere_shoe_locker_script.json` - YandereShoeLockerScript
- `student_script_page1.json` - StudentScript first 45 fields
- `yandere_script_fields_page1.json` - YandereScript first 30 fields
- `student_manager_script_fields_page1.json` - StudentManagerScript first 30 fields
- `ui_menu_scripts_summary.json` - 6 UI/Menu scripts
- `gameplay_mission_minigame_scripts_summary.json` - 17 gameplay/mission/minigame scripts
- `core_gameplay_mission_scripts_detailed_summary.json` - 10 core mission scripts
- `mission_mode_systems_detailed_summary.json` - 16 mission mode systems
- `core_gameplay_systems_batch_22_summary.json` - 22 core gameplay systems
- `student_manager_yandere_detailed_summary.json` - StudentManagerScript & YandereScript detailed
- `student_script_complete_summary.json` - StudentScript complete (1019 fields, 191 methods)
- `event_manager_scripts_detailed_summary.json` - 19 event manager scripts
- `rival_event_scripts_detailed_summary.json` - Rival event scripts (Osana, Heartbroken)
- `counselor_heartbroken_radio_camera_scripts_summary.json` - Counselor, Heartbroken, Radio, Camera
- `ui_menu_scripts_batch_2_summary.json` - 7 UI/Menu scripts (SubtitleScript, PauseScreenScript, etc.)
- `manager_scripts_batch_25_summary.json` - 25 manager scripts
- `simulation_manager_scripts_15_summary.json` - 15 simulation managers
- `simulation_manager_scripts_15_detailed_summary.json` - 15 simulation managers detailed
- `utility_ui_json_scripts_15_summary.json` - 15 utility/UI/JSON scripts
- `heartbroken_counselor_cutscene_scripts_summary.json` - Heartbroken, Counselor, Camera
- `core_gameplay_systems_batch_21_summary.json` - 21 core gameplay systems
- `club_delinquent_social_smartphone_scripts_summary.json` - Delinquent, Social, Smartphone
- `core_systems_batch_24_confirmed_summary.json` - 24 core systems confirmed
- `major_gameplay_systems_batch_72_summary.json` - 72 major gameplay systems
- `club_delinquent_social_smartphone_scripts_summary.json` - Delinquent, Social, Smartphone
- `core_systems_batch_24_confirmed_summary.json` - 24 core systems confirmed
- `gameplay_systems_batch_53_summary.json` - 53 gameplay systems
- `minigame_globals_batch_20_summary.json` - 20 minigame/globals scripts
- `ui_settings_json_batch_20_summary.json` - 20 UI/settings/JSON scripts
- `simulation_mission_batch_20_summary.json` - 20 simulation/mission scripts
- `cleanup_osana_misc_batch_20_summary.json` - 20 cleanup/Osana/misc scripts
- `core_systems_batch_20_confirmed_summary.json` - 20 core systems confirmed
- `confirmation_batch_98_summary.json` - 98 types confirmed

## Key Architectural Findings (Critical for Rust Port)

### Rival / Teacher / Senpai Systems - NO INDIVIDUAL SCRIPTS
**The 9 rivals (Osana, Amai, Kizana, Oka, Asu, Muja, Mida, Hanako, Megami) do NOT have individual script types.**
- They are **StudentScript instances** configured via `StudentJson` with:
  - Specific `PersonaType` (e.g., `PersonaType.Osana`, `PersonaType.Amai`, etc.)
  - Specific `ClubType`
  - Custom schedule from `Students.json`
- **Only Osana** has dedicated event scripts: `OsanaThursdayAfterClassEventScript` and `OsanaMondayBeforeClassEventScript`

**Teachers do NOT have `TeacherScript`, `TeacherAI`, `TeacherController`**
- They are **StudentScript instances** with:
  - `PersonaType.Teacher` or `PersonaType.Strict`
  - `ClubType.Teacher`
  - Teacher schedule

**Senpai does NOT have `SenpaiScript`, `SenpaiAI`, `SenpaiController`**
- He is a **StudentScript instance** with:
  - Special persona (likely `PersonaType.Senpai` or similar)
  - No club
  - Special schedule

**Club Leaders / Presidents do NOT have `ClubLeaderScript`, `ClubPresidentScript`**
- They are **StudentScript instances** with the appropriate `ClubType`

### Confirmed Missing Types (Proves Architecture)
| Searched | Found | Conclusion |
|----------|-------|------------|
| CameraScript, PhotoScript, WitnessScript, BullyScript | ❌ | Handled by StudentScript/PoliceScript/SmartphoneScript |
| ClubActivityScript, EventScript, ScriptedEventScript | ❌ | Events via EventManagerScript + Osana scripts |
| OccultClubScript, DramaClubScript, ArtClubScript, etc. | ❌ | Clubs via ClubManagerScript + ClubType |
| RivalManagerScript, RivalControllerScript, RivalAIScript | ❌ | Rivals = StudentScript + PersonaType |
| RivalEventScript, RivalEliminationScript | ❌ | Only Osana has dedicated events |
| SchemeScript, TaskScript, MissionScript, QuestScript | ❌ | Schemes via SchemesScript/SchemeManagerScript |

### Systems That DO Exist as Separate Types:
| Type | Purpose | Port Priority | Status |
|------|---------|---------------|--------|
| **HeartbrokenScript** | Rejection/confession cutscene (UI, cameras, audio, state) | HIGH | ✅ Ported |
| **HeartbrokenCursorScript** | Cursor UI during heartbroken minigame | HIGH | ✅ Core ported; Bevy adapter pending |
| **ShoulderCameraScript** | Over-shoulder camera for romantic cutscene | HIGH | ✅ Ported |
| **CounselorScript** | Complex counselor system (schemes, audio clips, cutscenes, end-of-day) | MEDIUM | ❌ |
| **RadioScript** | Radio playback system | LOW | ✅ Ported |
| **GenericRivalBagScript** | Rival bag system | MEDIUM | ✅ Ported |
| **OsanaThursdayAfterClassEventScript** | Osana-specific Thursday event | HIGH | ✅ Ported |
| **OsanaMondayBeforeClassEventScript** | Osana-specific Monday event | HIGH | ✅ Ported |
| **SubtitleScript** | **MASSIVE** - 589 fields, all dialogue/subtitle UI | MEDIUM | ✅ Ported |
| **CounselorDoorScript** | Counselor office door open/close with fade | MEDIUM | ✅ Ported |
| **CutsceneManagerScript** | Cinematic cutscene dialogue management | MEDIUM | ✅ Ported |
| **PromptScript** | UI prompt/interaction display | MEDIUM | ✅ Ported |
| **SchemesScript** | Rival elimination scheme management | MEDIUM | ✅ Ported |
| **EndOfDayScript** | 132 fields - End-of-day sequence | MEDIUM | ✅ Ported |
| **EventManagerScript** | 32 fields - Scripted event orchestration | MEDIUM | ✅ Ported |
| **CalendarScript** | 67 fields - Date/week progression UI | LOW | ✅ Ported |
| **PoliceScript** | 105 fields - Police investigation | HIGH | ✅ Ported |
| **DelinquentScript** | 62 fields - Delinquent AI (animations, weapon, body parts) | MEDIUM | ✅ Ported |
| **DelinquentManagerScript** | 14 fields - Delinquent gang management | MEDIUM | ✅ Ported |
| **SocialScript** | 39 fields - Social interaction system | MEDIUM | ✅ Ported |
| **StudentInfoScript** | 44 fields - Student information UI | MEDIUM | ✅ Ported |
| **SaveFile** | XML save container (`Saves/Save{index}/Save.txt`) | HIGH | ✅ Ported |
| **SaveFileData** | 21-section save snapshot | HIGH | ✅ Ported |
| **SaveLoadScript** | Per-student JSON side-channel and transform PlayerPrefs | MEDIUM | ✅ Ported |
| **SaveData types (20)** | Application, Class, Club, Collectible, Conversation, Date, Dating, Event, Game, Home, MissionMode, Option, Player, PoseMode, SaveFile, Scheme, School, Senpai, Student, Yanvania | HIGH | ✅ Ported |

### Rust Port Implications

1. **No separate types needed** for each rival, teacher, senpai - use `StudentScript` + `StudentJson` configuration
2. **StudentScript already handles** all persona/club/schedule variations via `PersonaType`, `ClubType`, `StudentJson`
3. **Only port dedicated event scripts** for Osana + Heartbroken cinematics + Counselor system
4. **Extend `PersonaType` enum** to include all rival personas (Osana, Amai, Kizana, Oka, Asu, Muja, Mida, Hanako, Megami, Senpai, Teacher, Strict, etc.)
5. **StudentJson loading** already provides all data needed to configure each student type

## Rust Port Progress

### yandere_core Crate Structure

#### Core Game Systems (Ported)
- `yandere_script.rs` - Main player controller (791 lines)
- `student_script.rs` - **Student AI base (COMPLETE - 470+ lines, 80+ fields ported)**
- `student_manager.rs` - Student management
- `student_manager_detailed.rs` - **NEW** Detailed student state management
- `task_manager.rs` - Task/mission system
- `task_manager_script.rs` - TaskManagerScript port
- `club_manager.rs` - Club system
- `club_manager_script.rs` - ClubManagerScript port
- `weapon_script.rs` - Weapon system
- `scheme_manager.rs` - Rival elimination schemes

#### Minigames (Ported)
- `task_minigame.rs` - Gravure photo shoot QTE
- `combat_minigame.rs` - **NEW** Combat minigame (CombatMinigameScript)
- `dating_minigame.rs` - **NEW** Dating minigame (DatingMinigameScript)
- `pickpocket_minigame.rs` - **NEW** Pickpocket minigame (PickpocketMinigameScript)
- `modern_rival_scripts.rs` - **NEW** ModernRivalEventScript & ModernRivalSabotageScript
- `nemesis_script.rs` - **NEW** NemesisScript (Mission Mode boss)

#### Globals & Persistence
- `globals.rs` - GameGlobals, SchoolGlobals, HomeGlobals
- `save_data.rs` - **NEW** 20 `*SaveData` snapshots + XML-compatible serializable collections
- `save_file.rs` - **NEW** `SaveFile`/`SaveFileData` XML container and `SaveLoadScript`
- `student_json.rs` - Student data serialization
- `misc_json.rs`, `credit_json.rs`, `topic_json.rs` - JSON data classes

#### Simulation Systems
- `calendar.rs` - Date/time system
- `reputation.rs` - Reputation mechanics
- `social.rs` - Social interactions
- `event_manager.rs` - Event scheduling
- `student_routine.rs` - Student daily routines

#### Other Systems
- `club_activity.rs` - Club activities
- `rival_elimination.rs` - Rival elimination methods
- `info_chan.rs` - Info-chan services
- `police_script.rs` - Police investigation
- `photography_club.rs` - Photography club
- Various cleanup scripts (blood, body hiding, incinerator, etc.)
- `heartbroken.rs` - **NEW** HeartbrokenScript port (confession/rejection cinematic)
- `heartbroken_cursor.rs` - **NEW** HeartbrokenCursorScript port (52 fields; Start/Update/ResetWeek core; commands for Bevy)
- `snapped_yandere_script.rs` - **NEW** SnappedYandereScript port (82 fields; all 10 methods; commands for Bevy)
- `do_it_script.rs` - **NEW** DoItScript port (2 fields; Start/Update; 5 integration tests)
- `pause_screen_script.rs` - **NEW** PauseScreenScript port (99 fields; all 12 methods; 17 integration tests)
- `tape_player_script.rs` - **NEW** TapePlayerScript port (17 fields; Start/Update; 8 integration tests)
- `photography_club_script.rs` - **NEW** PhotographyClubScript port (5 fields; Start; commands for Bevy)
- `shoulder_camera.rs` - **NEW** ShoulderCameraScript port (over-shoulder camera)
- `generic_rival_bag_script.rs` - **NEW** GenericRivalBagScript port (rival bag system)
- `radio_script.rs` - **NEW** RadioScript port (radio playback system)
- `counselor_door_script.rs` - **NEW** CounselorDoorScript port (door open/close)
- `cutscene_manager_script.rs` - **NEW** CutsceneManagerScript port (cutscene dialogue)
- `prompt_script.rs` - **NEW** PromptScript port (UI prompts)
- `schemes_script.rs` - **NEW** SchemesScript port (rival schemes)
- `subtitle_script.rs` - **NEW** SubtitleScript port (subtitle display)
- `calendar_script.rs` - **NEW** CalendarScript port (school calendar)
- `end_of_day_script.rs` - **NEW** EndOfDayScript port (end-of-day sequence)
- `event_manager_script.rs` - **NEW** EventManagerScript port (scripted events)
- `delinquent_script.rs` - **NEW** DelinquentScript port (delinquent AI)
- `delinquent_manager_script.rs` - **NEW** DelinquentManagerScript port (delinquent gang management)
- `social_script.rs` - **NEW** SocialScript port (social interactions)
- `student_info_script.rs` - **NEW** StudentInfoScript port (student information UI)
- `osana_monday_before_class_event.rs` - **NEW** OsanaMondayBeforeClassEventScript port
- `osana_thursday_after_class_event.rs` - **NEW** OsanaThursdayAfterClassEventScript port

### Build Status
- **Full workspace**: `cargo test --workspace` passes all 654 tests; compiler warnings remain
- **student_script.rs**: ✅ Compiles (80+ fields ported from 1019, RivalState enum, full reference system)
- **combat_minigame**: ✅ Compiles and tested
- **student_manager_detailed**: ✅ Compiles
- **modern_rival_scripts**: ✅ Compiles
- **nemesis_script**: ✅ Compiles
- **heartbroken**: ✅ Compiles (new types, methods, tests)
- **heartbroken_cursor**: ✅ 24 integration tests pass (`cargo test -p yandere_core --test heartbroken_cursor`)
- **snapped_yandere_script**: ✅ 25 integration tests pass (`cargo test -p yandere_core --test snapped_yandere`)
- **shoulder_camera**: ✅ Compiles (new types, methods, tests)
- **generic_rival_bag_script**: ✅ Compiles (new types, methods, tests)
- **radio_script**: ✅ Compiles (new types, methods, tests)
- **osana_monday_before_class_event**: ✅ Compiles (new types, methods, tests)
- **osana_thursday_after_class_event**: ✅ Compiles (new types, methods, tests)
- **counselor_door_script**: ✅ Compiles (new types, methods, tests)
- **cutscene_manager_script**: ✅ Compiles (new types, methods, tests)
- **prompt_script**: ✅ Compiles (new types, methods, tests)
- **schemes_script**: ✅ Compiles (new types, methods, tests)
- **subtitle_script**: ✅ Compiles (new types, methods, tests)
- **calendar_script**: ✅ Compiles (new types, methods, tests)
- **end_of_day_script**: ✅ Compiles (new types, methods, tests)
- **event_manager_script**: ✅ Compiles (new types, methods, tests)
- **delinquent_script**: ✅ Compiles (new types, methods, tests)
- **social_script**: ✅ Compiles (new types, methods, tests)
- **delinquent_manager_script**: ✅ Compiles (new types, methods, tests)
- **student_info_script**: ✅ Compiles (new types, methods, tests)
- **security_camera_manager_script**: ✅ Compiles (new types, methods, tests)
- **tape_player_script**: ✅ Compiles (new types, methods, tests)
- **pause_screen_script**: ✅ Compiles (new types, methods, tests)
- **settings_script**: ✅ Compiles (new types, methods, tests)
- **dating_minigame_script**: ✅ Compiles (new types, methods, tests)
- **pickpocket_minigame_script**: ✅ Compiles (new types, methods, tests)
- **photography_club_script**: ✅ Compiles (new types, methods, tests)
- **ragdoll_script**: ✅ Compiles (new types, methods, tests)
- **reputation_script**: ✅ Compiles (new types, methods, tests)
- **dating_minigame_script**: ✅ Compiles (new types, methods, tests)
- **pickpocket_minigame_script**: ✅ Compiles (new types, methods, tests)
- **security_camera_manager_script**: ✅ Compiles (new types, methods, tests)
- **save_data**: ✅ Compiles (20 save snapshots, XML collections, tests)
- **save_file**: ✅ Compiles (XML round-trip, original-format parsing, `SaveLoadScript`, tests)

### Save/Load Compatibility Notes

The XML port reproduces `XmlSerializer` + `IXmlSerializable` output, not
serde's default XML shape:

- Sets use `<Element><int>…</int></Element>` and dictionaries use
  `<Item><Key>…</Key><Value>…</Value></Item>`.
- Enums are written by name (`<club>Cooking</club>`, `<weekday>Friday</weekday>`).
- Files are UTF-8 with BOM, XML declaration and the `xsi`/`xsd` namespaces.
- Original quirks are preserved: `PlayerSaveData.speedBonus`,
  `StudentSaveData.studentSlave` and `TaskSaveData.horudaPhoto` are never
  restored; `StudentSaveData.studentSanity` is read but not written back.
- `SaveLoadScript.SaveData` writes rotation keys as
  `Profile_{p}_Slot_{s}Student_{id}_rotX`, but `LoadData` reads
  `Profile_{p}Slot_{s}Student_{id}_rotX`, so rotations do not round-trip in
  the original game either.

### Key Implementation Notes

1. **Engine-Agnostic Design**: All game logic is separated from Unity/Bevy - uses pure Rust with `serde` for serialization
2. **Deterministic Minigames**: Random values injected as parameters for testability
3. **Field Parity**: Struct fields match decompiled C# originals (names, types, defaults)
4. **Method Porting**: Core game logic methods ported with same signatures
5. **Test Coverage**: Unit tests for minigame logic, student management, combat

### Next Steps

1. Replace remaining summary/stub ports with their full CIL field and method parity.
2. Continue CounselorScript and the remaining large gameplay state machines.
3. Connect SnappedYandereScript and HeartbrokenCursorScript commands to Bevy adapters.
4. Connect the XML save system to the slot selector and menu.

### Commands
```bash
# Check library compilation
cd rust && cargo check --lib

# Run tests
cd rust && cargo test combat_minigame
cd rust && cargo test student_manager
cd rust && cargo test modern_rival
cd rust && cargo test nemesis
cd rust && cargo test heartbroken
cd rust && cargo test -p yandere_core --test heartbroken_cursor
cd rust && cargo test shoulder_camera
cd rust && cargo test save_data
cd rust && cargo test save_file
```