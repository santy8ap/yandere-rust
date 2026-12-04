//! Engine-independent port of `PauseScreenScript` (0x02000431).
//!
//! Canonical evidence: `decompiled/rea/pause_screen_script/` for
//! Assembly-CSharp SHA-256 `ba1cad558f9a7661e7e8da093cf071d9ecca313beab3d2ab96134a2a7c3708a4`.
//! Unity objects remain opaque handles. Every engine read is supplied in a
//! context and every engine write/call is returned as an explicit command.

use serde::{Deserialize, Serialize};

use crate::math::{lerp, Color, Vector3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseTarget {
    Root,
    PromptParent,
    SubtitlePanel,
    YandereSubtitle,
    OsanaEventSubtitle,
    Panel,
    PromptLabel(usize),
    SelectionLabel,
    QuitLabel,
    YesLabel,
    SaveLoadHeader,
    Wifi,
    NewSettingsCursor,
    PhoneIcon(usize),
    PhoneShadow(usize),
    EightiesPhoneIcon(usize),
    EightiesPhoneShadow(usize),
    ChildLabel(usize),
    MissionModeLabel,
    MissionModeIcons,
    NewMissionModeWindow,
    YouTubeCountdownParent,
    YouTubeChatMenu,
    YouTubeInitializeWindow,
    YouTubeCommandWindow,
    StudentInfoMenu,
    InventoryMenu,
    PhotoGallery,
    SaveLoadMenu,
    NewSettings,
    ServiceMenu,
    SocialMedia,
    AudioMenu,
    FavorMenu,
    FavorBountyMenu,
    IdeasMenu,
    Tutorials,
    PassTime,
    Schedule,
    TaskList,
    Stats,
    SchemesSubMenu,
    LoadingScreen,
    ControlMenu,
    SchemesMenu,
    StudentInfo,
    DropsMenu,
    MainMenu,
    HomeButton,
    Notepad,
    Phone,
    GamepadSony,
    GamepadXbox,
    Keyboard,
    RpgCamera,
    YandereBlur,
    YanderePhone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAudioClip {
    TakeOutPhone,
    PutAwayPhone,
    MenuForward,
    MenuSelect,
    MenuBack,
}

/// Calls into other gameplay scripts or writes state owned by globals. These
/// are commands rather than direct Rust dependencies so the core stays Bevy-
/// and Unity-independent.
#[derive(Clone, Debug, PartialEq)]
pub enum PauseAction {
    SetHairPhysics(bool),
    SetMultiMission(bool),
    ScheduleStart,
    StopAiming,
    SetYandereVision(bool),
    SetYandereTimer(f32),
    SetYandereMopping(bool),
    SetYandereAudioVolume(f32),
    SetYandereSanity(f32),
    SetHomeYandereCanMove(bool),
    UnequipYandere,
    DropHeldItem,
    ResetYandereEffects,
    ResetArmedAnimationWeights(usize),
    SetStudentInEvent {
        index: usize,
        in_event: bool,
    },
    SetStudentKidnapped {
        student_id: i32,
        kidnapped: i32,
    },
    SetStudentSanity {
        student_id: i32,
        sanity: i32,
    },
    SetPrisonerChosen(i32),
    SetStudentSlave(i32),
    SetPreviousPrisoner(i32),
    SetPreviousSanity(i32),
    SetAlphabetMode(bool),
    SetLateForSchool(bool),
    SetNight(bool),
    PhotoGalleryGetPhotos,
    TaskListReset,
    TaskListUpdate,
    TaskListUpdateInfo,
    StatsUpdate,
    PlayFavorMenuAudio,
    StudentInfoStart,
    StudentInfoUpdatePortraits,
    SetStudentInfoGrabbedPortraits(bool),
    StudentInfoUpdateHighlight,
    SaveLoadMode {
        loading: bool,
        saving: bool,
    },
    /// Set both SaveLoadMenu.Column and SaveLoadMenu.Row to 1.
    SaveLoadResetGrid,
    SaveLoadUpdateHighlight,
    SaveLoadGetThumbnails,
    SetNewTitleScreenSpeed(f32),
    SetSettingsSelection(i32),
    SettingsUpdateLabels,
    AudioMenuUpdateText,
    MissionModeChangeMusic,
    TutorialUpdateList,
    TutorialUpdateInfo,
    InventoryUpdateLabels,
    SocialMediaReset,
    SocialMediaUpdateHighlight,
    PassTimeGetCurrentTime,
    SetClockTimeSkip {
        target_time: f32,
    },
    UpdateChroma(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum PauseScreenCommand {
    SetTimeScale(f32),
    SetActive { target: PauseTarget, active: bool },
    SetEnabled { target: PauseTarget, enabled: bool },
    SetLocalPosition { target: PauseTarget, value: Vector3 },
    SetLocalScale { target: PauseTarget, value: Vector3 },
    SetLocalEulerAngles { target: PauseTarget, value: Vector3 },
    SetColor { target: PauseTarget, value: Color },
    SetAlpha { target: PauseTarget, value: f32 },
    SetText { target: PauseTarget, text: String },
    SetSpriteName { target: PauseTarget, name: String },
    SetLabelEffectNone(PauseTarget),
    SetAudioPitch(f32),
    PlayClip(PauseAudioClip),
    ClearPromptBar,
    UpdatePromptBar,
    SetPromptBarVisible(bool),
    SetCursor { locked: bool, visible: bool },
    Invoke(PauseAction),
    Log(String),
    LoadScene(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PauseStartContext {
    pub active_scene: String,
    pub hair_physics: bool,
    pub multi_mission: bool,
    pub eighties: bool,
    pub no_info: bool,
    pub mission_mode: bool,
    pub week: i32,
    pub local_euler: Vector3,
    pub phone_icon_colors: Vec<Color>,
    pub eighties_phone_icon_colors: Vec<Color>,
    pub menu_select_pitch: f32,
}

impl Default for PauseStartContext {
    fn default() -> Self {
        Self {
            active_scene: String::new(),
            hair_physics: false,
            multi_mission: false,
            eighties: false,
            no_info: false,
            mission_mode: false,
            week: 0,
            local_euler: Vector3::ZERO,
            phone_icon_colors: vec![Color::WHITE; 19],
            eighties_phone_icon_colors: vec![Color::WHITE; 19],
            menu_select_pitch: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PauseJumpToQuitContext {
    pub police_fade_out: bool,
    pub time_skip: bool,
    pub noticed: bool,
    pub talking: bool,
    pub dismembering: bool,
    pub rpg_camera_present: bool,
    pub blur_present: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PauseExitPhoneContext {
    pub talking: bool,
    pub dismembering: bool,
    pub laughing: bool,
    pub subtitle_position: Vector3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PauseStudentState {
    pub student_id: i32,
    pub name: String,
    pub alive: bool,
    pub alarmed: bool,
    pub vomiting: bool,
    pub eating_snack: bool,
    pub fleeing: bool,
    pub burning: bool,
    pub guarding: bool,
    pub electrocuted: bool,
    pub electrified: bool,
    pub hunting: bool,
    pub confessing: bool,
    pub investigating: bool,
    pub camera_reacting: bool,
    pub searching_for_phone: bool,
    pub wet: bool,
    pub special_rival_death_reaction: bool,
    pub tranquilized_on_ground: bool,
    pub tranq_case_victim: bool,
    pub in_event: bool,
}

impl Default for PauseStudentState {
    fn default() -> Self {
        Self {
            student_id: 0,
            name: String::new(),
            alive: true,
            alarmed: false,
            vomiting: false,
            eating_snack: false,
            fleeing: false,
            burning: false,
            guarding: false,
            electrocuted: false,
            electrified: false,
            hunting: false,
            confessing: false,
            investigating: false,
            camera_reacting: false,
            searching_for_phone: false,
            wet: false,
            special_rival_death_reaction: false,
            tranquilized_on_ground: false,
            tranq_case_victim: false,
            in_event: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PauseYandereState {
    pub snapping: bool,
    pub time_skipping: bool,
    pub talking: bool,
    pub laughing: bool,
    pub noticed: bool,
    pub in_class: bool,
    pub struggling: bool,
    pub won: bool,
    pub dismembering: bool,
    pub attacked: bool,
    pub can_move: bool,
    pub chased: bool,
    pub chasers: bool,
    pub yandere_vision: bool,
    pub dragging: bool,
    pub carrying: bool,
    pub invisible: bool,
    pub pick_up_present: bool,
    pub position_y: f32,
    pub luna_attacher_active: bool,
    pub hint_local_x: f32,
}

impl Default for PauseYandereState {
    fn default() -> Self {
        Self {
            snapping: false,
            time_skipping: false,
            talking: false,
            laughing: false,
            noticed: false,
            in_class: false,
            struggling: false,
            won: false,
            dismembering: false,
            attacked: false,
            can_move: true,
            chased: false,
            chasers: false,
            yandere_vision: false,
            dragging: false,
            carrying: false,
            invisible: false,
            pick_up_present: false,
            position_y: 0.0,
            luna_attacher_active: false,
            hint_local_x: 0.20430000126361847,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PauseSaveContext {
    pub students: Vec<Option<PauseStudentState>>,
    pub robot_chan_hunting: bool,
    pub prompt_on_ground: bool,
    pub yandere: PauseYandereState,
    pub mission_mode: bool,
    pub tarp_on_ground: bool,
    pub rival_id: usize,
    pub freezer_shove_phase: i32,
    pub iron_maiden_has_corpse: bool,
    pub bloody_clothing: i32,
    pub woodchipper_bucket_attached: bool,
    pub limb_children: usize,
    pub container_body_parts: i32,
    pub garbage_children_active: Vec<bool>,
    pub photo_evidence: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PauseInput {
    pub tapped_up: bool,
    pub tapped_down: bool,
    pub tapped_right: bool,
    pub tapped_left: bool,
    pub space_down: bool,
    pub start_down: bool,
    pub a_down: bool,
    pub a_up: bool,
    pub b_down: bool,
    pub b_up: bool,
    pub x_down: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PauseUpdateContext {
    pub unscaled_delta_time: f32,
    pub time_scale: f32,
    pub local_position: Vector3,
    pub local_scale: Vector3,
    pub local_euler: Vector3,
    pub panel_enabled: bool,
    pub main_menu_active: bool,
    pub new_settings_active: bool,
    pub pass_time_active: bool,
    pub youtube_initialize_window_active: bool,
    pub schedule_active: bool,
    pub hint_enabled: bool,
    pub student_manager_present: bool,
    pub home_yandere_can_move: bool,
    pub yandere_blur_present: bool,
    pub osana_event_subtitle_position: Vector3,
    pub yandere_subtitle_position: Vector3,
    pub police_fade_out: bool,
    pub map_show: bool,
    pub child_label_count: usize,
    pub phone_icon_colors: Vec<Color>,
    pub phone_icon_scales: Vec<Vector3>,
    pub egg_positions: Vec<Option<Vector3>>,
    pub yandere_position: Vector3,
    pub pass_time_target_time: i32,
    pub input_device_type: i32,
    pub sony_gamepad: bool,
    pub armed_animation_count: usize,
    pub student_slave: i32,
    pub previous_prisoner: i32,
    pub previous_sanity: i32,
    pub student_zero_sanity: i32,
    pub input: PauseInput,
    pub save: PauseSaveContext,
}

impl Default for PauseUpdateContext {
    fn default() -> Self {
        Self {
            unscaled_delta_time: 0.0,
            time_scale: 1.0,
            local_position: Vector3::ZERO,
            local_scale: Vector3::new(1.0, 1.0, 1.0),
            local_euler: Vector3::ZERO,
            panel_enabled: false,
            main_menu_active: true,
            new_settings_active: false,
            pass_time_active: false,
            youtube_initialize_window_active: false,
            schedule_active: false,
            hint_enabled: false,
            student_manager_present: false,
            home_yandere_can_move: true,
            yandere_blur_present: false,
            osana_event_subtitle_position: Vector3::ZERO,
            yandere_subtitle_position: Vector3::ZERO,
            police_fade_out: false,
            map_show: false,
            child_label_count: 0,
            phone_icon_colors: vec![Color::WHITE; 19],
            phone_icon_scales: vec![Vector3::new(1.0, 1.0, 1.0); 19],
            egg_positions: Vec::new(),
            yandere_position: Vector3::ZERO,
            pass_time_target_time: 0,
            input_device_type: 2,
            sony_gamepad: false,
            armed_animation_count: 0,
            student_slave: 0,
            previous_prisoner: 0,
            previous_sanity: 0,
            student_zero_sanity: 0,
            input: PauseInput::default(),
            save: PauseSaveContext::default(),
        }
    }
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PauseScreenScript {
    pub StudentInfoMenu: Option<usize>,
    pub YouTubeChatMenu: Option<usize>,
    pub InventoryMenu: Option<usize>,
    pub InputManager: Option<usize>,
    pub PhotoGallery: Option<usize>,
    pub SaveLoadMenu: Option<usize>,
    pub FreezerKill: Option<usize>,
    pub HomeYandere: Option<usize>,
    pub InputDevice: Option<usize>,
    pub MissionMode: Option<usize>,
    pub NewSettings: Option<usize>,
    pub SocialMedia: Option<usize>,
    pub HomeCamera: Option<usize>,
    pub IronMaiden: Option<usize>,
    pub ServiceMenu: Option<usize>,
    pub FavorMenu: Option<usize>,
    pub AudioMenu: Option<usize>,
    pub IdeasMenu: Option<usize>,
    pub PromptBar: Option<usize>,
    pub Tutorials: Option<usize>,
    pub PassTime: Option<usize>,
    pub Schedule: Option<usize>,
    pub TaskList: Option<usize>,
    pub Schemes: Option<usize>,
    pub Yandere: Option<usize>,
    pub RPGCamera: Option<usize>,
    pub Police: Option<usize>,
    pub Clock: Option<usize>,
    pub Stats: Option<usize>,
    pub Hint: Option<usize>,
    pub Map: Option<usize>,
    pub SelectionLabel: Option<usize>,
    pub QuitLabel: Option<usize>,
    pub YesLabel: Option<usize>,
    pub Panel: Option<usize>,
    pub Wifi: Option<usize>,
    pub NewMissionModeWindow: Option<usize>,
    pub MissionModeLabel: Option<usize>,
    pub MissionModeIcons: Option<usize>,
    pub SchemesSubMenu: Option<usize>,
    pub LoadingScreen: Option<usize>,
    pub ControlMenu: Option<usize>,
    pub SchemesMenu: Option<usize>,
    pub StudentInfo: Option<usize>,
    pub HomeButton: Option<usize>,
    pub DropsMenu: Option<usize>,
    pub MainMenu: Option<usize>,
    pub GamepadSony: Option<usize>,
    pub GamepadXbox: Option<usize>,
    pub Keyboard: Option<usize>,
    pub Notepad: Option<usize>,
    pub Phone: Option<usize>,
    pub SubtitlePanel: Option<usize>,
    pub PromptParent: Option<usize>,
    pub MyAudio: Option<usize>,
    pub TakeOutPhone: Option<usize>,
    pub PutAwayPhone: Option<usize>,
    pub MenuForward: Option<usize>,
    pub MenuSelect: Option<usize>,
    pub MenuBack: Option<usize>,
    pub EightiesSFX: Vec<Option<usize>>,
    pub PhoneIcons: Vec<Option<usize>>,
    pub PhoneShadows: Vec<Option<usize>>,
    pub EightiesPhoneIcons: Vec<Option<usize>>,
    pub EightiesPhoneShadows: Vec<Option<usize>>,
    pub SelectionNames: Vec<String>,
    pub Eggs: Vec<Option<usize>>,
    pub Speed: f32,
    pub LastSelected: i32,
    pub Selected: i32,
    pub Prompts: i32,
    pub Secret: i32,
    pub Focus: i32,
    pub ShowMissionModeDetails: bool,
    pub ViewingControlMenu: bool,
    pub PlayedSoundEffect: bool,
    pub CorrectingTime: bool,
    pub MultiMission: bool,
    pub ResettingDay: bool,
    pub BypassPhone: bool,
    pub EggsChecked: bool,
    pub InMainMenu: bool,
    pub FirstTime: bool,
    pub AtSchool: bool,
    pub PressedA: bool,
    pub PressedB: bool,
    pub Quitting: bool,
    pub Sideways: bool,
    pub InEditor: bool,
    pub Eighties: bool,
    pub Showing: bool,
    pub NoInfo: bool,
    pub Home: bool,
    pub Show: bool,
    pub Zoom: bool,
    pub Row: i32,
    pub Column: i32,
    pub SelectionsMade: i32,
    pub Reason: String,
}

impl Default for PauseScreenScript {
    fn default() -> Self {
        Self {
            StudentInfoMenu: None,
            YouTubeChatMenu: None,
            InventoryMenu: None,
            InputManager: None,
            PhotoGallery: None,
            SaveLoadMenu: None,
            FreezerKill: None,
            HomeYandere: None,
            InputDevice: None,
            MissionMode: None,
            NewSettings: None,
            SocialMedia: None,
            HomeCamera: None,
            IronMaiden: None,
            ServiceMenu: None,
            FavorMenu: None,
            AudioMenu: None,
            IdeasMenu: None,
            PromptBar: None,
            Tutorials: None,
            PassTime: None,
            Schedule: None,
            TaskList: None,
            Schemes: None,
            Yandere: None,
            RPGCamera: None,
            Police: None,
            Clock: None,
            Stats: None,
            Hint: None,
            Map: None,
            SelectionLabel: None,
            QuitLabel: None,
            YesLabel: None,
            Panel: None,
            Wifi: None,
            NewMissionModeWindow: None,
            MissionModeLabel: None,
            MissionModeIcons: None,
            SchemesSubMenu: None,
            LoadingScreen: None,
            ControlMenu: None,
            SchemesMenu: None,
            StudentInfo: None,
            HomeButton: None,
            DropsMenu: None,
            MainMenu: None,
            GamepadSony: None,
            GamepadXbox: None,
            Keyboard: None,
            Notepad: None,
            Phone: None,
            SubtitlePanel: None,
            PromptParent: None,
            MyAudio: None,
            TakeOutPhone: None,
            PutAwayPhone: None,
            MenuForward: None,
            MenuSelect: None,
            MenuBack: None,
            EightiesSFX: Vec::new(),
            PhoneIcons: Vec::new(),
            PhoneShadows: Vec::new(),
            EightiesPhoneIcons: Vec::new(),
            EightiesPhoneShadows: Vec::new(),
            SelectionNames: Vec::new(),
            Eggs: Vec::new(),
            Speed: 0.0,
            LastSelected: 1,
            Selected: 1,
            Prompts: 0,
            Secret: 0,
            Focus: 0,
            ShowMissionModeDetails: false,
            ViewingControlMenu: false,
            PlayedSoundEffect: false,
            CorrectingTime: false,
            MultiMission: false,
            ResettingDay: false,
            BypassPhone: false,
            EggsChecked: false,
            InMainMenu: false,
            FirstTime: false,
            AtSchool: false,
            PressedA: false,
            PressedB: false,
            Quitting: false,
            Sideways: false,
            InEditor: false,
            Eighties: false,
            Showing: false,
            NoInfo: false,
            Home: false,
            Show: false,
            Zoom: false,
            Row: 1,
            Column: 2,
            SelectionsMade: 0,
            Reason: String::new(),
        }
    }
}

fn active(target: PauseTarget, value: bool) -> PauseScreenCommand {
    PauseScreenCommand::SetActive {
        target,
        active: value,
    }
}

fn enabled(target: PauseTarget, value: bool) -> PauseScreenCommand {
    PauseScreenCommand::SetEnabled {
        target,
        enabled: value,
    }
}

fn text(target: PauseTarget, value: &str) -> PauseScreenCommand {
    PauseScreenCommand::SetText {
        target,
        text: value.into(),
    }
}

fn vector_lerp(from: Vector3, to: Vector3, t: f32) -> Vector3 {
    Vector3::new(
        lerp(from.x, to.x, t),
        lerp(from.y, to.y, t),
        lerp(from.z, to.z, t),
    )
}

/// Mirror writes that the same CIL frame reads again. This is local snapshot
/// bookkeeping only; the returned commands remain the sole engine side effect.
fn sync_update_context(context: &mut PauseUpdateContext, command: &PauseScreenCommand) {
    match command {
        PauseScreenCommand::SetTimeScale(value) => context.time_scale = *value,
        PauseScreenCommand::SetActive { target, active } => match target {
            PauseTarget::MainMenu => context.main_menu_active = *active,
            PauseTarget::NewSettings => context.new_settings_active = *active,
            PauseTarget::PassTime => context.pass_time_active = *active,
            PauseTarget::Schedule => context.schedule_active = *active,
            PauseTarget::YouTubeInitializeWindow => {
                context.youtube_initialize_window_active = *active
            }
            _ => {}
        },
        PauseScreenCommand::SetEnabled { target, enabled } => {
            if *target == PauseTarget::Panel {
                context.panel_enabled = *enabled;
            }
        }
        PauseScreenCommand::SetLocalPosition { target, value } => match target {
            PauseTarget::Root => context.local_position = *value,
            PauseTarget::OsanaEventSubtitle => context.osana_event_subtitle_position = *value,
            PauseTarget::YandereSubtitle => context.yandere_subtitle_position = *value,
            _ => {}
        },
        PauseScreenCommand::SetLocalScale { target, value } => match target {
            PauseTarget::Root => context.local_scale = *value,
            PauseTarget::PhoneIcon(index) => {
                if let Some(scale) = context.phone_icon_scales.get_mut(*index) {
                    *scale = *value;
                }
            }
            _ => {}
        },
        PauseScreenCommand::SetLocalEulerAngles { target, value } => {
            if *target == PauseTarget::Root {
                context.local_euler = *value;
            }
        }
        PauseScreenCommand::SetColor { target, value } => {
            if let PauseTarget::PhoneIcon(index) = target {
                if let Some(color) = context.phone_icon_colors.get_mut(*index) {
                    *color = *value;
                }
            }
        }
        PauseScreenCommand::SetAlpha { target, value } => {
            if let PauseTarget::PhoneIcon(index) = target {
                if let Some(color) = context.phone_icon_colors.get_mut(*index) {
                    color.a = *value;
                }
            }
        }
        _ => {}
    }
}

fn emit_update(
    commands: &mut Vec<PauseScreenCommand>,
    context: &mut PauseUpdateContext,
    command: PauseScreenCommand,
) {
    sync_update_context(context, &command);
    commands.push(command);
}

fn emit_update_many(
    commands: &mut Vec<PauseScreenCommand>,
    context: &mut PauseUpdateContext,
    new_commands: impl IntoIterator<Item = PauseScreenCommand>,
) {
    for command in new_commands {
        emit_update(commands, context, command);
    }
}

fn set_update_phone_alpha(
    commands: &mut Vec<PauseScreenCommand>,
    context: &mut PauseUpdateContext,
    index: usize,
    alpha: f32,
) {
    let current = context
        .phone_icon_colors
        .get(index)
        .copied()
        .unwrap_or(Color::WHITE);
    emit_update(
        commands,
        context,
        PauseScreenCommand::SetColor {
            target: PauseTarget::PhoneIcon(index),
            value: Color::new(current.r, current.g, current.b, alpha),
        },
    );
}

impl PauseScreenScript {
    /// Value/reference initialization plus `.ctor` (0x06001ebd).
    pub fn new() -> Self {
        Self::default()
    }

    /// Compatibility alias for the old generated stub; CIL's visible flag is `Show`.
    pub fn is_active(&self) -> bool {
        self.Show
    }

    /// Compatibility alias for the old generated stub; CIL's selection is 1-based.
    pub fn get_current_selection(&self) -> i32 {
        self.Selected
    }

    fn emit_prompt_bar(
        commands: &mut Vec<PauseScreenCommand>,
        context: &mut PauseUpdateContext,
        labels: &[(usize, &str)],
        show: Option<bool>,
    ) {
        emit_update(commands, context, PauseScreenCommand::ClearPromptBar);
        for (index, label) in labels {
            emit_update(
                commands,
                context,
                text(PauseTarget::PromptLabel(*index), label),
            );
        }
        emit_update(commands, context, PauseScreenCommand::UpdatePromptBar);
        if let Some(show) = show {
            emit_update(
                commands,
                context,
                PauseScreenCommand::SetPromptBarVisible(show),
            );
        }
    }

    fn open_save_load_menu(
        &mut self,
        loading: bool,
        commands: &mut Vec<PauseScreenCommand>,
        context: &mut PauseUpdateContext,
    ) {
        emit_update(commands, context, active(PauseTarget::SaveLoadMenu, true));
        emit_update(
            commands,
            context,
            text(
                PauseTarget::SaveLoadHeader,
                if loading { "Load Data" } else { "Save Data" },
            ),
        );
        commands.push(PauseScreenCommand::Invoke(PauseAction::SaveLoadMode {
            loading,
            saving: !loading,
        }));
        commands.push(PauseScreenCommand::Invoke(PauseAction::SaveLoadResetGrid));
        commands.push(PauseScreenCommand::Invoke(
            PauseAction::SaveLoadUpdateHighlight,
        ));
        commands.push(PauseScreenCommand::Invoke(
            PauseAction::SaveLoadGetThumbnails,
        ));
        emit_update(commands, context, active(PauseTarget::MainMenu, false));
        self.Sideways = true;
        Self::emit_prompt_bar(
            commands,
            context,
            &[
                (0, "Choose"),
                (1, "Back"),
                (2, "Delete"),
                (4, "Change"),
                (5, "Change"),
            ],
            Some(true),
        );
    }

    /// `Update`'s Xbox_A dispatcher for the 18 phone icons.
    fn select_main_menu_option(
        &mut self,
        commands: &mut Vec<PauseScreenCommand>,
        context: &mut PauseUpdateContext,
    ) {
        if context
            .phone_icon_colors
            .get(self.Selected.max(0) as usize)
            .map_or(0.0, |color| color.a)
            != 1.0
        {
            return;
        }
        match self.Selected {
            1 => {
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                emit_update(commands, context, active(PauseTarget::LoadingScreen, true));
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(1, "Back"), (4, "Change"), (5, "Change")],
                    None,
                );
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::PhotoGalleryGetPhotos,
                ));
            }
            2 => {
                emit_update(commands, context, active(PauseTarget::TaskList, true));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
                commands.push(PauseScreenCommand::Invoke(PauseAction::TaskListReset));
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(1, "Back"), (2, "Visit Profile"), (4, "Change")],
                    None,
                );
                commands.push(PauseScreenCommand::Invoke(PauseAction::TaskListUpdate));
                commands.push(PauseScreenCommand::Invoke(PauseAction::TaskListUpdateInfo));
            }
            3 => {
                if !context.save.yandere.can_move || context.save.yandere.dragging {
                    return;
                }
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::ResetArmedAnimationWeights(context.armed_animation_count),
                ));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(0, "Begin"), (1, "Back"), (4, "Adjust"), (5, "Change")],
                    None,
                );
                emit_update(commands, context, active(PauseTarget::PassTime, true));
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::PassTimeGetCurrentTime,
                ));
            }
            4 => {
                Self::emit_prompt_bar(commands, context, &[(1, "Exit")], None);
                emit_update(commands, context, active(PauseTarget::Stats, true));
                commands.push(PauseScreenCommand::Invoke(PauseAction::StatsUpdate));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
            }
            5 => {
                if !self.Eighties {
                    Self::emit_prompt_bar(
                        commands,
                        context,
                        &[(0, "Confirm"), (1, "Back"), (5, "Change")],
                        None,
                    );
                    emit_update(commands, context, active(PauseTarget::FavorMenu, true));
                    commands.push(PauseScreenCommand::Invoke(PauseAction::PlayFavorMenuAudio));
                    emit_update(commands, context, active(PauseTarget::MainMenu, false));
                    self.Sideways = true;
                } else {
                    Self::emit_prompt_bar(
                        commands,
                        context,
                        &[(0, "Confirm"), (1, "Back"), (4, "Change")],
                        Some(true),
                    );
                    emit_update(commands, context, active(PauseTarget::IdeasMenu, true));
                    emit_update(commands, context, active(PauseTarget::MainMenu, false));
                }
            }
            6 => {
                emit_update(
                    commands,
                    context,
                    active(PauseTarget::StudentInfoMenu, true),
                );
                if self.FirstTime {
                    commands.push(PauseScreenCommand::Invoke(PauseAction::StudentInfoStart));
                    // This assignment is intentionally `true`, matching the shipped CIL.
                    self.FirstTime = true;
                }
                commands.push(PauseScreenCommand::Log(
                    "Now commanding the game to UpdatePortraits() from PauseScreen.".into(),
                ));
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::StudentInfoUpdatePortraits,
                ));
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SetStudentInfoGrabbedPortraits(true),
                ));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(0, "View Info"), (1, "Back")],
                    Some(true),
                );
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::StudentInfoUpdateHighlight,
                ));
            }
            7 => self.open_save_load_menu(true, commands, context),
            8 => {
                emit_update(commands, context, active(PauseTarget::NewSettings, true));
                if context.yandere_blur_present {
                    emit_update(commands, context, enabled(PauseTarget::YandereBlur, false));
                }
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SetNewTitleScreenSpeed(3.0),
                ));
                emit_update(commands, context, enabled(PauseTarget::NewSettings, true));
                emit_update(
                    commands,
                    context,
                    PauseScreenCommand::SetAlpha {
                        target: PauseTarget::NewSettingsCursor,
                        value: 0.0,
                    },
                );
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SetSettingsSelection(1),
                ));
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SettingsUpdateLabels,
                ));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
            }
            9 => self.open_save_load_menu(false, commands, context),
            10 => {
                if !context.save.mission_mode {
                    emit_update(commands, context, active(PauseTarget::AudioMenu, true));
                    commands.push(PauseScreenCommand::Invoke(PauseAction::AudioMenuUpdateText));
                    emit_update(commands, context, active(PauseTarget::MainMenu, false));
                    Self::emit_prompt_bar(
                        commands,
                        context,
                        &[(0, "Play"), (1, "Back"), (4, "Change")],
                        Some(true),
                    );
                } else {
                    emit_update(
                        commands,
                        context,
                        PauseScreenCommand::SetLocalScale {
                            target: PauseTarget::PhoneIcon(self.Selected.max(0) as usize),
                            value: Vector3::new(1.0, 1.0, 1.0),
                        },
                    );
                    commands.push(PauseScreenCommand::Invoke(
                        PauseAction::MissionModeChangeMusic,
                    ));
                }
            }
            11 => {
                emit_update(commands, context, active(PauseTarget::Tutorials, true));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(0, "Confirm"), (1, "Back"), (4, "Change")],
                    None,
                );
                commands.push(PauseScreenCommand::Invoke(PauseAction::TutorialUpdateList));
                commands.push(PauseScreenCommand::Invoke(PauseAction::TutorialUpdateInfo));
            }
            12 => {
                for target in [
                    PauseTarget::GamepadSony,
                    PauseTarget::GamepadXbox,
                    PauseTarget::Keyboard,
                ] {
                    emit_update(commands, context, active(target, false));
                }
                let device = if context.input_device_type == 1 {
                    if context.sony_gamepad {
                        PauseTarget::GamepadSony
                    } else {
                        PauseTarget::GamepadXbox
                    }
                } else {
                    PauseTarget::Keyboard
                };
                emit_update(commands, context, active(device, true));
                // The shipped method redundantly deactivates and reactivates ControlMenu.
                emit_update(commands, context, active(PauseTarget::ControlMenu, false));
                emit_update(commands, context, active(PauseTarget::ControlMenu, true));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.ViewingControlMenu = true;
                self.Sideways = true;
                Self::emit_prompt_bar(commands, context, &[(1, "Back")], Some(true));
            }
            13 => {
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::InventoryUpdateLabels,
                ));
                emit_update(commands, context, active(PauseTarget::InventoryMenu, true));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
                Self::emit_prompt_bar(
                    commands,
                    context,
                    &[(1, "Back"), (5, "Change Category")],
                    Some(true),
                );
            }
            14 => {
                emit_update(
                    commands,
                    context,
                    text(
                        PauseTarget::QuitLabel,
                        "Do you wish to return to the main menu?",
                    ),
                );
                emit_update(commands, context, text(PauseTarget::YesLabel, "Yes"));
                Self::emit_prompt_bar(commands, context, &[], Some(false));
                self.ResettingDay = false;
                self.Quitting = true;
                emit_update(commands, context, active(PauseTarget::HomeButton, false));
            }
            15 => {
                emit_update(
                    commands,
                    context,
                    text(PauseTarget::QuitLabel, "Do you wish to restart the day?"),
                );
                if context.save.mission_mode {
                    emit_update(commands, context, text(PauseTarget::YesLabel, "Yes"));
                    emit_update(commands, context, active(PauseTarget::HomeButton, false));
                } else {
                    emit_update(
                        commands,
                        context,
                        text(PauseTarget::YesLabel, "Yes, at school"),
                    );
                    emit_update(commands, context, active(PauseTarget::HomeButton, true));
                }
                Self::emit_prompt_bar(commands, context, &[], Some(false));
                self.ResettingDay = true;
                self.Quitting = true;
            }
            16 => {
                emit_update(
                    commands,
                    context,
                    active(PauseTarget::YouTubeChatMenu, true),
                );
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                self.Sideways = true;
                emit_update(commands, context, PauseScreenCommand::ClearPromptBar);
                emit_update(
                    commands,
                    context,
                    text(PauseTarget::PromptLabel(0), "Confirm"),
                );
                emit_update(commands, context, text(PauseTarget::PromptLabel(1), "Back"));
                if !context.youtube_initialize_window_active {
                    for (index, label) in [(0, "Toggle"), (2, "Connect"), (4, "Scroll")] {
                        emit_update(
                            commands,
                            context,
                            text(PauseTarget::PromptLabel(index), label),
                        );
                    }
                    emit_update(
                        commands,
                        context,
                        PauseScreenCommand::SetCursor {
                            locked: false,
                            visible: true,
                        },
                    );
                }
                emit_update(commands, context, PauseScreenCommand::UpdatePromptBar);
                emit_update(
                    commands,
                    context,
                    PauseScreenCommand::SetPromptBarVisible(true),
                );
            }
            17 => {
                let new_commands = self.show_schedule_screen(context.hint_enabled);
                emit_update_many(commands, context, new_commands);
            }
            18 => {
                emit_update(commands, context, active(PauseTarget::SocialMedia, true));
                emit_update(commands, context, active(PauseTarget::MainMenu, false));
                commands.push(PauseScreenCommand::Invoke(PauseAction::SocialMediaReset));
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SocialMediaUpdateHighlight,
                ));
            }
            _ => {}
        }
    }

    fn start_phone_alpha(
        commands: &mut Vec<PauseScreenCommand>,
        colors: &mut [Color],
        index: usize,
        alpha: f32,
    ) {
        let current = colors.get(index).copied().unwrap_or(Color::WHITE);
        let value = Color::new(current.r, current.g, current.b, alpha);
        if let Some(color) = colors.get_mut(index) {
            *color = value;
        }
        commands.push(PauseScreenCommand::SetColor {
            target: PauseTarget::PhoneIcon(index),
            value,
        });
    }

    /// Port of `Start` (0x06001eb2).
    pub fn start<F>(
        &mut self,
        mut context: PauseStartContext,
        random_pitch: &mut F,
    ) -> Vec<PauseScreenCommand>
    where
        F: FnMut() -> f32,
    {
        let root_euler = context.local_euler;
        let mut commands = vec![PauseScreenCommand::Invoke(PauseAction::SetHairPhysics(
            !context.hair_physics,
        ))];
        if context.active_scene != "SchoolScene" {
            commands.push(PauseScreenCommand::Invoke(PauseAction::SetMultiMission(
                false,
            )));
            context.multi_mission = false;
        } else {
            self.AtSchool = true;
        }
        if !context.multi_mission {
            commands.push(active(PauseTarget::MissionModeLabel, false));
        }
        self.MultiMission = context.multi_mission;
        commands.extend([
            PauseScreenCommand::SetLocalPosition {
                target: PauseTarget::Root,
                value: Vector3::new(1351.0, 0.0, 0.0),
            },
            PauseScreenCommand::SetLocalScale {
                target: PauseTarget::Root,
                value: Vector3::new(0.9133334159851074, 0.9133334159851074, 0.9133334159851074),
            },
            PauseScreenCommand::SetLocalEulerAngles {
                target: PauseTarget::Root,
                value: Vector3::new(root_euler.x, root_euler.y, 0.0),
            },
        ]);
        if !self.Home {
            commands.push(active(PauseTarget::YouTubeCountdownParent, false));
        }
        commands.extend(self.disable_everything());
        commands.extend([
            active(PauseTarget::YouTubeInitializeWindow, true),
            active(PauseTarget::YouTubeCommandWindow, false),
        ]);

        if context.eighties {
            self.Eighties = true;
            for index in 1..19 {
                commands.extend([
                    enabled(PauseTarget::EightiesPhoneIcon(index), true),
                    enabled(PauseTarget::EightiesPhoneShadow(index), true),
                    enabled(PauseTarget::PhoneIcon(index), false),
                    enabled(PauseTarget::PhoneShadow(index), false),
                ]);
                let color = context
                    .phone_icon_colors
                    .get(index)
                    .copied()
                    .unwrap_or(Color::WHITE);
                if let Some(target) = context.eighties_phone_icon_colors.get_mut(index) {
                    *target = color;
                }
                commands.push(PauseScreenCommand::SetColor {
                    target: PauseTarget::EightiesPhoneIcon(index),
                    value: color,
                });
            }
            if let Some(name) = self.SelectionNames.get_mut(5) {
                *name = "Ideas".into();
            }
            if let Some(name) = self.SelectionNames.get_mut(18) {
                *name = "Nothing".into();
            }
            Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 17, 0.5);
            Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 18, 0.5);
            commands.extend([
                active(PauseTarget::Notepad, true),
                active(PauseTarget::Phone, false),
                active(PauseTarget::Wifi, false),
            ]);
            self.MenuSelect = self.EightiesSFX.get(1).copied().flatten();
            self.MenuForward = self.EightiesSFX.get(2).copied().flatten();
            self.MenuBack = self.EightiesSFX.get(3).copied().flatten();
        } else {
            for index in 1..19 {
                commands.extend([
                    enabled(PauseTarget::EightiesPhoneIcon(index), false),
                    enabled(PauseTarget::EightiesPhoneShadow(index), false),
                ]);
            }
            self.NoInfo = context.no_info;
        }

        if context.active_scene != "SchoolScene" {
            commands.push(active(PauseTarget::MissionModeIcons, false));
            if !self.Eighties {
                Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 5, 0.5);
            }
            for index in [8, 9, 10, 11, 13, 15, 16, 17, 18] {
                Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, index, 0.5);
            }
            if self.NewMissionModeWindow.is_some() {
                commands.push(active(PauseTarget::NewMissionModeWindow, false));
            }
        }

        if context.mission_mode {
            for index in [7, 9, 17, 18] {
                Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, index, 0.5);
            }
            Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 10, 1.0);
        }
        if self.NoInfo {
            Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 5, 0.5);
        }

        for index in 1..self.PhoneIcons.len() {
            if context
                .phone_icon_colors
                .get(index)
                .is_some_and(|color| color.a == 0.5)
            {
                commands.extend([
                    enabled(PauseTarget::PhoneShadow(index), false),
                    enabled(PauseTarget::EightiesPhoneShadow(index), false),
                ]);
            }
        }
        for index in 1..self.EightiesPhoneIcons.len() {
            if context
                .eighties_phone_icon_colors
                .get(index)
                .is_some_and(|color| color.a == 0.5)
            {
                commands.push(enabled(PauseTarget::EightiesPhoneShadow(index), false));
            }
        }
        if context.week < 2 {
            Self::start_phone_alpha(&mut commands, &mut context.phone_icon_colors, 18, 0.5);
            commands.push(enabled(PauseTarget::PhoneShadow(18), false));
        }

        let save_alpha = context
            .phone_icon_colors
            .get(9)
            .map_or(1.0, |color| color.a);
        commands.extend(self.update_selection_lazy(save_alpha, random_pitch));
        self.CorrectingTime = false;
        commands.extend([
            text(
                PauseTarget::QuitLabel,
                "Do you wish to return to the main menu?",
            ),
            text(PauseTarget::YesLabel, "Yes"),
            active(PauseTarget::HomeButton, false),
        ]);
        commands
    }

    fn animate_root(
        &self,
        commands: &mut Vec<PauseScreenCommand>,
        context: &mut PauseUpdateContext,
        position: Vector3,
        scale: Vector3,
        euler: Option<Vector3>,
    ) {
        let new_position = vector_lerp(context.local_position, position, self.Speed);
        emit_update(
            commands,
            context,
            PauseScreenCommand::SetLocalPosition {
                target: PauseTarget::Root,
                value: new_position,
            },
        );
        let new_scale = vector_lerp(context.local_scale, scale, self.Speed);
        emit_update(
            commands,
            context,
            PauseScreenCommand::SetLocalScale {
                target: PauseTarget::Root,
                value: new_scale,
            },
        );
        if let Some(euler) = euler {
            let new_euler = vector_lerp(context.local_euler, euler, self.Speed);
            emit_update(
                commands,
                context,
                PauseScreenCommand::SetLocalEulerAngles {
                    target: PauseTarget::Root,
                    value: new_euler,
                },
            );
        }
    }

    /// Port of `Update` (0x06001eb3), including phone presentation, all menu
    /// selections, pass-time/control routes and quit/reset navigation.
    pub fn update<F>(
        &mut self,
        mut context: PauseUpdateContext,
        random_pitch: &mut F,
    ) -> Vec<PauseScreenCommand>
    where
        F: FnMut() -> f32,
    {
        let root_euler = context.local_euler;
        let new_settings_active = context.new_settings_active;
        self.Speed = context.unscaled_delta_time * 10.0;
        let mut commands = Vec::new();
        if context.police_fade_out || context.map_show {
            return commands;
        }

        if !self.Show {
            if self.Showing && self.PlayedSoundEffect {
                commands.push(PauseScreenCommand::PlayClip(PauseAudioClip::PutAwayPhone));
                self.PlayedSoundEffect = false;
            }

            if context.local_position.x > 1350.0 {
                if context.panel_enabled {
                    emit_update(
                        &mut commands,
                        &mut context,
                        enabled(PauseTarget::Panel, false),
                    );
                    for command in [
                        PauseScreenCommand::SetLocalPosition {
                            target: PauseTarget::Root,
                            value: Vector3::new(1351.0, 50.0, 0.0),
                        },
                        PauseScreenCommand::SetLocalScale {
                            target: PauseTarget::Root,
                            value: Vector3::new(
                                0.9133334159851074,
                                0.9133334159851074,
                                0.9133334159851074,
                            ),
                        },
                        PauseScreenCommand::SetLocalEulerAngles {
                            target: PauseTarget::Root,
                            value: Vector3::ZERO,
                        },
                    ] {
                        emit_update(&mut commands, &mut context, command);
                    }
                }
            } else {
                self.animate_root(
                    &mut commands,
                    &mut context,
                    Vector3::new(1351.0, 50.0, 0.0),
                    Vector3::new(0.9133334159851074, 0.9133334159851074, 0.9133334159851074),
                    Some(Vector3::new(root_euler.x, root_euler.y, 0.0)),
                );
            }

            if self.CorrectingTime && context.time_scale < 0.8999999761581421 {
                let corrected = lerp(context.time_scale, 1.0, self.Speed);
                emit_update(
                    &mut commands,
                    &mut context,
                    PauseScreenCommand::SetTimeScale(corrected),
                );
                if corrected > 0.8999999761581421 {
                    self.CorrectingTime = false;
                    emit_update(
                        &mut commands,
                        &mut context,
                        PauseScreenCommand::SetTimeScale(1.0),
                    );
                }
            }
            if !context.input.start_down {
                return commands;
            }

            if context.student_manager_present {
                for target in [
                    PauseTarget::OsanaEventSubtitle,
                    PauseTarget::YandereSubtitle,
                ] {
                    let current = if target == PauseTarget::OsanaEventSubtitle {
                        context.osana_event_subtitle_position
                    } else {
                        context.yandere_subtitle_position
                    };
                    emit_update(
                        &mut commands,
                        &mut context,
                        PauseScreenCommand::SetLocalPosition {
                            target,
                            value: Vector3::new(current.x + 20000.0, current.y, current.z),
                        },
                    );
                }
            }
            if self.Eighties {
                let new_commands = self.blacken_all_text(context.child_label_count);
                emit_update_many(&mut commands, &mut context, new_commands);
            }

            if self.Home {
                if !context.home_yandere_can_move {
                    return commands;
                }
                Self::emit_prompt_bar(
                    &mut commands,
                    &mut context,
                    &[(0, "Accept"), (1, "Exit"), (4, "Choose")],
                    Some(true),
                );
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SetHomeYandereCanMove(false),
                ));
                set_update_phone_alpha(&mut commands, &mut context, 3, 0.5);
                emit_update(
                    &mut commands,
                    &mut context,
                    enabled(PauseTarget::PhoneShadow(3), false),
                );
                emit_update(
                    &mut commands,
                    &mut context,
                    enabled(PauseTarget::EightiesPhoneShadow(3), false),
                );
                emit_update(
                    &mut commands,
                    &mut context,
                    enabled(PauseTarget::Panel, true),
                );
                self.Sideways = false;
                self.Show = true;
                return commands;
            }

            let yandere = context.save.yandere;
            if yandere.snapping
                || yandere.time_skipping
                || yandere.talking
                || yandere.noticed
                || yandere.in_class
                || yandere.struggling
                || yandere.won
                || yandere.dismembering
                || yandere.attacked
                || !yandere.can_move
                || yandere.chased
                || yandere.chasers
                || yandere.yandere_vision
                || !(context.time_scale > 0.00009999999747378752)
                || yandere.hint_local_x != 0.20430000126361847
                || context.schedule_active
            {
                return commands;
            }

            commands.push(PauseScreenCommand::Invoke(PauseAction::StopAiming));
            emit_update(
                &mut commands,
                &mut context,
                PauseScreenCommand::SetLocalScale {
                    target: PauseTarget::PromptParent,
                    value: Vector3::ZERO,
                },
            );
            commands.extend([
                PauseScreenCommand::Invoke(PauseAction::SetYandereVision(false)),
                PauseScreenCommand::Invoke(PauseAction::SetYandereTimer(0.0)),
                PauseScreenCommand::Invoke(PauseAction::SetYandereMopping(false)),
            ]);
            emit_update(
                &mut commands,
                &mut context,
                enabled(PauseTarget::YandereBlur, true),
            );
            emit_update(
                &mut commands,
                &mut context,
                enabled(PauseTarget::Panel, true),
            );
            self.Sideways = false;
            self.Show = true;
            Self::emit_prompt_bar(
                &mut commands,
                &mut context,
                &[(0, "Accept"), (1, "Exit"), (4, "Choose"), (5, "Choose")],
                Some(true),
            );
            let pass_time_disabled = !yandere.can_move || yandere.dragging || yandere.carrying;
            set_update_phone_alpha(
                &mut commands,
                &mut context,
                3,
                if pass_time_disabled { 0.5 } else { 1.0 },
            );
            emit_update(
                &mut commands,
                &mut context,
                enabled(PauseTarget::PhoneShadow(3), !pass_time_disabled),
            );
            emit_update(
                &mut commands,
                &mut context,
                enabled(PauseTarget::EightiesPhoneShadow(3), !pass_time_disabled),
            );
            let new_commands = self.check_if_save_possible(&context.save);
            emit_update_many(&mut commands, &mut context, new_commands);
            let save_alpha = context
                .phone_icon_colors
                .get(9)
                .map_or(1.0, |color| color.a);
            let new_commands = self.update_selection_lazy(save_alpha, random_pitch);
            emit_update_many(&mut commands, &mut context, new_commands);
            let new_commands = self.disable_everything();
            emit_update_many(&mut commands, &mut context, new_commands);
            return commands;
        }

        if !self.PlayedSoundEffect {
            commands.push(PauseScreenCommand::PlayClip(PauseAudioClip::TakeOutPhone));
            self.PlayedSoundEffect = true;
            self.Showing = true;
        }
        if !self.EggsChecked {
            let mut nearest = 99999.0;
            for position in context.egg_positions.iter().flatten() {
                let distance = Vector3::distance(context.yandere_position, *position);
                if distance < nearest {
                    nearest = distance;
                }
            }
            let sprite = if nearest < 5.0 {
                "5Bars"
            } else if nearest < 10.0 {
                "4Bars"
            } else if nearest < 15.0 {
                "3Bars"
            } else if nearest < 20.0 {
                "2Bars"
            } else if nearest < 25.0 {
                "1Bars"
            } else {
                "0Bars"
            };
            emit_update(
                &mut commands,
                &mut context,
                PauseScreenCommand::SetSpriteName {
                    target: PauseTarget::Wifi,
                    name: sprite.into(),
                },
            );
            self.EggsChecked = true;
        }

        if !self.Home {
            let time_scale = lerp(context.time_scale, 0.0, self.Speed);
            emit_update(
                &mut commands,
                &mut context,
                PauseScreenCommand::SetTimeScale(time_scale),
            );
            emit_update(
                &mut commands,
                &mut context,
                enabled(PauseTarget::RpgCamera, false),
            );
        }

        if self.ShowMissionModeDetails {
            self.animate_root(
                &mut commands,
                &mut context,
                Vector3::new(0.0, 1200.0, 0.0),
                Vector3::new(1.0, 1.0, 1.0),
                Some(Vector3::ZERO),
            );
        } else if self.Quitting {
            self.animate_root(
                &mut commands,
                &mut context,
                Vector3::new(0.0, -1200.0, 0.0),
                Vector3::new(1.0, 1.0, 1.0),
                None,
            );
        } else if self.Sideways {
            self.animate_root(
                &mut commands,
                &mut context,
                Vector3::new(0.0, 35.0, 0.0),
                Vector3::new(1.7799999713897705, 1.7799999713897705, 1.7799999713897705),
                Some(Vector3::new(root_euler.x, root_euler.y, 90.0)),
            );
        } else if self.Zoom {
            let y = match self.Focus {
                0 => -576.6666870117188,
                2 => 675.0,
                _ => 0.0,
            };
            self.animate_root(
                &mut commands,
                &mut context,
                Vector3::new(0.0, y, 0.0),
                Vector3::new(2.0, 2.0, 2.0),
                Some(Vector3::new(root_euler.x, root_euler.y, 0.0)),
            );
        } else {
            self.animate_root(
                &mut commands,
                &mut context,
                if new_settings_active {
                    Vector3::new(1320.0, 49.0, 0.0)
                } else {
                    Vector3::new(0.0, 49.0, 0.0)
                },
                Vector3::new(0.9150000214576721, 0.9150000214576721, 0.9150000214576721),
                Some(Vector3::new(root_euler.x, root_euler.y, 0.0)),
            );
        }

        if context.main_menu_active && !self.Quitting {
            if !self.InMainMenu {
                commands.push(PauseScreenCommand::PlayClip(PauseAudioClip::MenuBack));
                self.InMainMenu = true;
            }
            if context.input.tapped_up {
                self.Row -= 1;
                let alpha = context
                    .phone_icon_colors
                    .get(9)
                    .map_or(1.0, |color| color.a);
                let new_commands = self.update_selection_lazy(alpha, &mut *random_pitch);
                emit_update_many(&mut commands, &mut context, new_commands);
            }
            if context.input.tapped_down {
                self.Row += 1;
                let alpha = context
                    .phone_icon_colors
                    .get(9)
                    .map_or(1.0, |color| color.a);
                let new_commands = self.update_selection_lazy(alpha, &mut *random_pitch);
                emit_update_many(&mut commands, &mut context, new_commands);
            }
            if context.input.tapped_right {
                self.Column += 1;
                let alpha = context
                    .phone_icon_colors
                    .get(9)
                    .map_or(1.0, |color| color.a);
                let new_commands = self.update_selection_lazy(alpha, &mut *random_pitch);
                emit_update_many(&mut commands, &mut context, new_commands);
            }
            if context.input.tapped_left {
                self.Column -= 1;
                let alpha = context
                    .phone_icon_colors
                    .get(9)
                    .map_or(1.0, |color| color.a);
                let new_commands = self.update_selection_lazy(alpha, &mut *random_pitch);
                emit_update_many(&mut commands, &mut context, new_commands);
            }
            if context.input.space_down && self.MultiMission {
                self.ShowMissionModeDetails = !self.ShowMissionModeDetails;
            }
            if self.ShowMissionModeDetails && context.input.b_down {
                self.ShowMissionModeDetails = false;
            }

            for index in 1..self.PhoneIcons.len() {
                if self.PhoneIcons[index].is_none() {
                    continue;
                }
                let target = if self.Selected == index as i32 {
                    Vector3::new(1.5, 1.5, 1.5)
                } else {
                    Vector3::new(1.0, 1.0, 1.0)
                };
                let current = context
                    .phone_icon_scales
                    .get(index)
                    .copied()
                    .unwrap_or(Vector3::new(1.0, 1.0, 1.0));
                let value = vector_lerp(current, target, self.Speed);
                emit_update(
                    &mut commands,
                    &mut context,
                    PauseScreenCommand::SetLocalScale {
                        target: PauseTarget::PhoneIcon(index),
                        value,
                    },
                );
            }

            if !self.ShowMissionModeDetails {
                if context.input.a_down {
                    self.PressedA = true;
                    if self.Eighties {
                        let new_commands = self.blacken_all_text(context.child_label_count);
                        emit_update_many(&mut commands, &mut context, new_commands);
                    }
                    self.select_main_menu_option(&mut commands, &mut context);
                } else if !self.PressedB {
                    if context.input.start_down || context.input.b_down {
                        let exit_context = PauseExitPhoneContext {
                            talking: context.save.yandere.talking,
                            dismembering: context.save.yandere.dismembering,
                            laughing: context.save.yandere.laughing,
                            subtitle_position: context.yandere_subtitle_position,
                        };
                        let new_commands = self.exit_phone(exit_context);
                        emit_update_many(&mut commands, &mut context, new_commands);
                    }
                } else if context.input.b_up {
                    self.PressedB = false;
                }
            }
        }

        if !self.PressedA {
            if context.pass_time_active {
                if context.input.a_down {
                    if context.save.yandere.pick_up_present {
                        commands.push(PauseScreenCommand::Invoke(PauseAction::DropHeldItem));
                    }
                    commands.push(PauseScreenCommand::Invoke(PauseAction::UnequipYandere));
                    emit_update(
                        &mut commands,
                        &mut context,
                        enabled(PauseTarget::YandereBlur, false),
                    );
                    emit_update(
                        &mut commands,
                        &mut context,
                        enabled(PauseTarget::RpgCamera, true),
                    );
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::PassTime, false),
                    );
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::MainMenu, true),
                    );
                    self.Show = false;
                    Self::emit_prompt_bar(
                        &mut commands,
                        &mut context,
                        &[(0, "Minigame"), (1, "Stop")],
                        None,
                    );
                    commands.push(PauseScreenCommand::Invoke(PauseAction::SetClockTimeSkip {
                        target_time: context.pass_time_target_time as f32,
                    }));
                    emit_update(
                        &mut commands,
                        &mut context,
                        PauseScreenCommand::SetTimeScale(1.0),
                    );
                    commands.push(PauseScreenCommand::Invoke(PauseAction::ResetYandereEffects));
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::YanderePhone, true),
                    );
                } else if context.input.b_down {
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::MainMenu, true),
                    );
                    Self::emit_prompt_bar(
                        &mut commands,
                        &mut context,
                        &[(0, "Accept"), (1, "Exit"), (4, "Choose"), (5, "Choose")],
                        None,
                    );
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::PassTime, false),
                    );
                }
            }

            if self.ViewingControlMenu {
                for target in [
                    PauseTarget::GamepadSony,
                    PauseTarget::GamepadXbox,
                    PauseTarget::Keyboard,
                ] {
                    emit_update(&mut commands, &mut context, active(target, false));
                }
                let device = if context.input_device_type == 1 {
                    if context.sony_gamepad {
                        PauseTarget::GamepadSony
                    } else {
                        PauseTarget::GamepadXbox
                    }
                } else {
                    PauseTarget::Keyboard
                };
                emit_update(&mut commands, &mut context, active(device, true));
                if context.input.b_down {
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::MainMenu, true),
                    );
                    Self::emit_prompt_bar(
                        &mut commands,
                        &mut context,
                        &[(0, "Accept"), (1, "Exit"), (4, "Choose"), (5, "Choose")],
                        None,
                    );
                    emit_update(
                        &mut commands,
                        &mut context,
                        active(PauseTarget::ControlMenu, false),
                    );
                    self.ViewingControlMenu = false;
                    self.Sideways = false;
                }
            }

            if self.Quitting {
                if context.input.a_down {
                    if self.ResettingDay {
                        commands.push(PauseScreenCommand::LoadScene("LoadingScene".into()));
                    } else {
                        commands.push(PauseScreenCommand::Invoke(PauseAction::SetAlphabetMode(
                            false,
                        )));
                        commands.push(PauseScreenCommand::LoadScene("NewTitleScene".into()));
                    }
                } else if context.input.x_down {
                    if self.ResettingDay && !context.save.mission_mode {
                        commands.extend([
                            PauseScreenCommand::Log(format!(
                                "We're returning home. StudentGlobals.StudentSlave is: {}",
                                context.student_slave
                            )),
                            PauseScreenCommand::Log(format!(
                                "and StudentGlobals.PreviousPrisoner is: {}",
                                context.previous_prisoner
                            )),
                            PauseScreenCommand::Invoke(PauseAction::SetAlphabetMode(false)),
                        ]);
                        if context.student_slave > 0 {
                            commands.extend([
                                PauseScreenCommand::Invoke(PauseAction::SetStudentKidnapped {
                                    student_id: context.student_slave,
                                    kidnapped: 1,
                                }),
                                PauseScreenCommand::Invoke(PauseAction::SetPrisonerChosen(0)),
                                PauseScreenCommand::Invoke(PauseAction::SetStudentSlave(0)),
                            ]);
                        } else if context.previous_prisoner > 0 {
                            commands.extend([
                                PauseScreenCommand::Log(format!(
                                    "StudentGlobals.PreviousSanity is: {}",
                                    context.previous_sanity
                                )),
                                PauseScreenCommand::Invoke(PauseAction::SetStudentSanity {
                                    student_id: context.previous_prisoner,
                                    sanity: context.previous_sanity,
                                }),
                                PauseScreenCommand::Invoke(PauseAction::SetPreviousPrisoner(0)),
                                PauseScreenCommand::Invoke(PauseAction::SetPreviousSanity(0)),
                                PauseScreenCommand::Log(format!(
                                    "So, StudentGlobals.GetStudentSanity(StudentGlobals.PreviousPrisoner) should now be: {}",
                                    context.student_zero_sanity
                                )),
                            ]);
                        }
                        commands.extend([
                            PauseScreenCommand::Invoke(PauseAction::SetLateForSchool(false)),
                            PauseScreenCommand::Invoke(PauseAction::SetNight(false)),
                            PauseScreenCommand::Invoke(PauseAction::SetYandereSanity(100.0)),
                            PauseScreenCommand::Invoke(PauseAction::ResetYandereEffects),
                            PauseScreenCommand::Invoke(PauseAction::UpdateChroma(0.0)),
                            PauseScreenCommand::LoadScene("HomeScene".into()),
                        ]);
                    }
                } else if context.input.b_down {
                    Self::emit_prompt_bar(
                        &mut commands,
                        &mut context,
                        &[(0, "Accept"), (1, "Exit"), (4, "Choose"), (5, "Choose")],
                        Some(true),
                    );
                    self.Quitting = false;
                    if self.BypassPhone {
                        emit_update(
                            &mut commands,
                            &mut context,
                            PauseScreenCommand::SetLocalPosition {
                                target: PauseTarget::Root,
                                value: Vector3::new(1351.0, 0.0, 0.0),
                            },
                        );
                        let exit_context = PauseExitPhoneContext {
                            talking: context.save.yandere.talking,
                            dismembering: context.save.yandere.dismembering,
                            laughing: context.save.yandere.laughing,
                            subtitle_position: context.yandere_subtitle_position,
                        };
                        let new_commands = self.exit_phone(exit_context);
                        emit_update_many(&mut commands, &mut context, new_commands);
                    }
                }
            }
        }

        if self.Eighties {
            for index in 1..self.PhoneIcons.len() {
                let color = context
                    .phone_icon_colors
                    .get(index)
                    .copied()
                    .unwrap_or(Color::WHITE);
                emit_update(
                    &mut commands,
                    &mut context,
                    PauseScreenCommand::SetColor {
                        target: PauseTarget::EightiesPhoneIcon(index),
                        value: color,
                    },
                );
            }
        }
        if context.input.a_up {
            self.PressedA = false;
        }
        if !context.main_menu_active && self.InMainMenu {
            commands.push(PauseScreenCommand::PlayClip(PauseAudioClip::MenuForward));
            self.InMainMenu = false;
        }
        commands
    }

    /// Port of `ShowScheduleScreen` (0x06001eb4).
    pub fn show_schedule_screen(&mut self, hint_enabled: bool) -> Vec<PauseScreenCommand> {
        self.Sideways = true;
        self.Show = true;
        vec![
            active(PauseTarget::Schedule, true),
            PauseScreenCommand::Invoke(PauseAction::ScheduleStart),
            active(PauseTarget::MainMenu, false),
            enabled(PauseTarget::Panel, true),
            PauseScreenCommand::ClearPromptBar,
            text(PauseTarget::PromptLabel(1), "Back"),
            text(PauseTarget::PromptLabel(2), "View Schemes"),
            text(
                PauseTarget::PromptLabel(3),
                if hint_enabled {
                    "Disable Hints"
                } else {
                    "Enable Hints"
                },
            ),
            text(PauseTarget::PromptLabel(6), "Change Day"),
            PauseScreenCommand::UpdatePromptBar,
            PauseScreenCommand::SetPromptBarVisible(true),
        ]
    }

    /// Port of `JumpToQuit` (0x06001eb5).
    pub fn jump_to_quit(&mut self, context: PauseJumpToQuitContext) -> Vec<PauseScreenCommand> {
        if !self.Home && (context.police_fade_out || context.time_skip || context.noticed) {
            return Vec::new();
        }

        let mut commands = vec![
            PauseScreenCommand::SetLocalPosition {
                target: PauseTarget::Root,
                value: Vector3::new(0.0, -1200.0, 0.0),
            },
            PauseScreenCommand::Invoke(PauseAction::SetYandereVision(false)),
        ];
        if !context.talking && !context.dismembering && context.rpg_camera_present {
            commands.push(enabled(PauseTarget::RpgCamera, false));
            commands.push(PauseScreenCommand::Invoke(PauseAction::StopAiming));
        }
        commands.extend([
            text(
                PauseTarget::QuitLabel,
                "Do you wish to return to the main menu?",
            ),
            PauseScreenCommand::ClearPromptBar,
            PauseScreenCommand::SetPromptBarVisible(false),
        ]);
        if context.blur_present {
            commands.push(enabled(PauseTarget::YandereBlur, true));
        }
        self.ResettingDay = false;
        self.BypassPhone = true;
        self.Quitting = true;
        self.Show = true;
        commands.push(enabled(PauseTarget::Panel, true));
        commands
    }

    /// Port of `ExitPhone` (0x06001eb6).
    pub fn exit_phone(&mut self, context: PauseExitPhoneContext) -> Vec<PauseScreenCommand> {
        let mut commands = Vec::new();
        if !self.Home {
            commands.extend([
                PauseScreenCommand::SetLocalScale {
                    target: PauseTarget::PromptParent,
                    value: Vector3::new(1.0, 1.0, 1.0),
                },
                enabled(PauseTarget::YandereBlur, false),
            ]);
            self.CorrectingTime = true;
            if !context.talking && !context.dismembering {
                commands.push(enabled(PauseTarget::RpgCamera, true));
            }
            if context.laughing {
                commands.push(PauseScreenCommand::Invoke(
                    PauseAction::SetYandereAudioVolume(1.0),
                ));
            }
            commands.push(PauseScreenCommand::SetLocalPosition {
                target: PauseTarget::YandereSubtitle,
                value: Vector3::new(
                    0.0,
                    context.subtitle_position.y,
                    context.subtitle_position.z,
                ),
            });
        } else {
            commands.push(PauseScreenCommand::Invoke(
                PauseAction::SetHomeYandereCanMove(true),
            ));
        }
        commands.extend([
            PauseScreenCommand::ClearPromptBar,
            PauseScreenCommand::SetPromptBarVisible(false),
        ]);
        self.BypassPhone = false;
        self.EggsChecked = false;
        self.PressedA = false;
        self.Show = false;
        commands
    }

    /// Port of `UpdateSelection` (0x06001eb7). `phone_icon_9_alpha` is the
    /// current NGUI alpha and `random_pitch` is Unity's Random.Range(0.9, 1.1).
    pub fn update_selection(
        &mut self,
        phone_icon_9_alpha: f32,
        random_pitch: f32,
    ) -> Vec<PauseScreenCommand> {
        self.update_selection_lazy(phone_icon_9_alpha, || random_pitch)
    }

    fn update_selection_lazy<F>(
        &mut self,
        phone_icon_9_alpha: f32,
        mut random_pitch: F,
    ) -> Vec<PauseScreenCommand>
    where
        F: FnMut() -> f32,
    {
        self.LastSelected = self.Selected;
        self.SelectionsMade += 1;
        if self.Row < 0 {
            self.Row = 5;
        } else if self.Row > 5 {
            self.Row = 0;
        }
        if self.Column < 1 {
            self.Column = 3;
        } else if self.Column > 3 {
            self.Column = 1;
        }
        self.Selected = self.Row * 3 + self.Column;

        let mut label = self
            .SelectionNames
            .get(self.Selected.max(0) as usize)
            .cloned()
            .unwrap_or_default();
        if self.AtSchool && self.Selected == 9 && phone_icon_9_alpha == 0.5 {
            label = self.Reason.clone();
        }
        let mut commands = vec![PauseScreenCommand::SetText {
            target: PauseTarget::SelectionLabel,
            text: label,
        }];
        if self.Selected != self.LastSelected && self.SelectionsMade > 0 {
            commands.push(PauseScreenCommand::SetAudioPitch(random_pitch()));
            commands.push(PauseScreenCommand::PlayClip(PauseAudioClip::MenuSelect));
        }
        commands
    }

    fn block_save(
        &mut self,
        commands: &mut Vec<PauseScreenCommand>,
        save_alpha: &mut f32,
        reason: &str,
    ) {
        *save_alpha = 0.5;
        commands.push(PauseScreenCommand::SetColor {
            target: PauseTarget::PhoneIcon(9),
            value: Color::new(1.0, 1.0, 1.0, 0.5),
        });
        self.Reason = reason.into();
    }

    /// Port of `CheckIfSavePossible` (0x06001eb8). Student and scene state is
    /// a read snapshot; dead-student event resets are returned as commands.
    pub fn check_if_save_possible(
        &mut self,
        context: &PauseSaveContext,
    ) -> Vec<PauseScreenCommand> {
        let mut commands = vec![PauseScreenCommand::Log(
            "Checking to see if it's possible to save the game.".into(),
        )];

        for (index, student) in context.students.iter().enumerate().take(85).skip(1) {
            if student.as_ref().is_some_and(|student| !student.alive) {
                commands.push(PauseScreenCommand::Invoke(PauseAction::SetStudentInEvent {
                    index,
                    in_event: false,
                }));
            }
        }

        commands.push(PauseScreenCommand::SetColor {
            target: PauseTarget::PhoneIcon(9),
            value: Color::WHITE,
        });
        commands.extend([
            enabled(PauseTarget::PhoneShadow(9), !self.Eighties),
            enabled(PauseTarget::EightiesPhoneShadow(9), self.Eighties),
        ]);

        let mut save_alpha = 1.0;
        if self.AtSchool {
            for student in context.students.iter().skip(1).flatten() {
                if !student.alive {
                    continue;
                }
                if student.alarmed {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is alarmed.",
                    );
                }
                if student.vomiting {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is vomiting.",
                    );
                }
                if student.eating_snack {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is eating a snack.",
                    );
                }
                if student.fleeing {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is fleeing in fear.",
                    );
                }
                if student.burning {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is burning to death.",
                    );
                }
                if student.guarding && student.alive {
                    commands.push(PauseScreenCommand::Log(format!(
                        "The student who is Guarding is: Student #{}, {}",
                        student.student_id, student.name
                    )));
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is guarding a corpse.",
                    );
                }
                if student.electrocuted || student.electrified {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is being electrocuted.",
                    );
                }
                if student.hunting || context.robot_chan_hunting {
                    commands.push(PauseScreenCommand::Log(format!(
                        "RobotChan.Hunting is: {}",
                        if context.robot_chan_hunting {
                            "True"
                        } else {
                            "False"
                        }
                    )));
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game when a student is about to be murdered.",
                    );
                }
                if student.confessing {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is confessing their love.",
                    );
                }
                if student.investigating {
                    commands.push(PauseScreenCommand::Log(format!(
                        "{} is investigating.",
                        student.name
                    )));
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is investigating something.",
                    );
                }
                if student.camera_reacting {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is posing for a photograph.",
                    );
                }
                if student.searching_for_phone {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is searching for a lost phone.",
                    );
                }
                if student.wet {
                    self.block_save(
                        &mut commands,
                        &mut save_alpha,
                        "You cannot save the game while a student is wet with any kind of liquid.",
                    );
                }
                if student.special_rival_death_reaction {
                    self.block_save(&mut commands, &mut save_alpha, "You cannot save the game while a student is reacting to a death or corpse.");
                }
                if student.tranquilized_on_ground && !student.tranq_case_victim {
                    self.block_save(&mut commands, &mut save_alpha, "You cannot save the game while a student is tranquilized and sleeping on the ground.");
                }
            }

            if context.prompt_on_ground {
                commands.push(PauseScreenCommand::Log(
                    "An object named Prompt is on the ground at school...".into(),
                ));
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while a key is on the ground.",
                );
            }
            if context.yandere.invisible {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while invisible.",
                );
            }
            if context.mission_mode {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game during Mission Mode.",
                );
            }
            if context.yandere.dragging {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while dragging a dead body.",
                );
            }
            if context.tarp_on_ground {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while tarp is on the ground.",
                );
            }
            if context
                .students
                .get(1)
                .and_then(Option::as_ref)
                .is_some_and(|student| student.in_event)
            {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while Senpai is in an event.",
                );
            }
            if context
                .students
                .get(context.rival_id)
                .and_then(Option::as_ref)
                .is_some_and(|student| student.in_event)
            {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while a Rival Event is occuring.",
                );
            }
            if context.yandere.pick_up_present {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while you are holding that object.",
                );
            }
            if context.freezer_shove_phase > 0 {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while a student is freezing to death.",
                );
            }
            if context.iron_maiden_has_corpse {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while a corpse is inside the iron maiden.",
                );
            }
            if context.bloody_clothing > 0 {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while bloody clothing is present at school.",
                );
            }
            if context.woodchipper_bucket_attached {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while a bucket is attached to a woodchipper.",
                );
            }
            let garbage_has_limbs = !context.garbage_children_active.is_empty()
                && Self::has_active_children(&context.garbage_children_active);
            if context.limb_children > 0 || context.container_body_parts > 0 || garbage_has_limbs {
                self.block_save(
                    &mut commands,
                    &mut save_alpha,
                    "You cannot save the game while dismembered limbs are present at school.",
                );
            }
            if context.photo_evidence > 0 {
                self.block_save(&mut commands, &mut save_alpha, "You cannot save the game while a smartphone containing incriminating evidence is present at school.");
            }
        }

        if save_alpha == 0.5 {
            commands.extend([
                enabled(PauseTarget::PhoneShadow(9), false),
                enabled(PauseTarget::EightiesPhoneShadow(9), false),
            ]);
        }

        commands.extend([
            PauseScreenCommand::SetAlpha {
                target: PauseTarget::PhoneIcon(3),
                value: 1.0,
            },
            enabled(PauseTarget::PhoneShadow(3), !self.Eighties),
            enabled(PauseTarget::EightiesPhoneShadow(3), self.Eighties),
        ]);
        if context.yandere.position_y > 100.0
            || context.yandere.luna_attacher_active
            || context.yandere.carrying
            || context.yandere.dragging
        {
            commands.extend([
                PauseScreenCommand::SetAlpha {
                    target: PauseTarget::PhoneIcon(3),
                    value: 0.5,
                },
                enabled(PauseTarget::PhoneShadow(3), false),
                enabled(PauseTarget::EightiesPhoneShadow(3), false),
            ]);
        }
        commands
    }

    /// Port of `UpdateSubtitleSize` (0x06001eb9).
    pub fn update_subtitle_size(&self, subtitle_size: i32) -> Vec<PauseScreenCommand> {
        let (position, scale) = match subtitle_size {
            1 => (Vector3::new(0.0, 1.0, 0.0), Vector3::ZERO),
            2 => (
                Vector3::new(0.0, 0.0, 1.0),
                Vector3::new(
                    0.0010000000474974513,
                    0.0010000000474974513,
                    0.0010000000474974513,
                ),
            ),
            3 => (
                Vector3::new(0.0, 0.11333329975605011, 1.0),
                Vector3::new(
                    0.0013333299430087209,
                    0.0013333299430087209,
                    0.0013333299430087209,
                ),
            ),
            _ => return Vec::new(),
        };
        vec![
            PauseScreenCommand::SetLocalPosition {
                target: PauseTarget::SubtitlePanel,
                value: position,
            },
            PauseScreenCommand::SetLocalScale {
                target: PauseTarget::SubtitlePanel,
                value: scale,
            },
        ]
    }

    /// Port of `BlackenAllText` (0x06001eba). The adapter supplies the number
    /// of labels returned by `GetComponentsInChildren<UILabel>()`.
    pub fn blacken_all_text(&self, label_count: usize) -> Vec<PauseScreenCommand> {
        let mut commands = Vec::with_capacity(label_count * 2);
        for index in 0..label_count {
            commands.push(PauseScreenCommand::SetColor {
                target: PauseTarget::ChildLabel(index),
                value: Color::BLACK,
            });
            commands.push(PauseScreenCommand::SetLabelEffectNone(
                PauseTarget::ChildLabel(index),
            ));
        }
        commands
    }

    /// Port of `DisableEverything` (0x06001ebb).
    pub fn disable_everything(&self) -> Vec<PauseScreenCommand> {
        let mut commands: Vec<_> = [
            PauseTarget::FavorBountyMenu,
            PauseTarget::StudentInfoMenu,
            PauseTarget::YouTubeChatMenu,
            PauseTarget::InventoryMenu,
            PauseTarget::PhotoGallery,
            PauseTarget::SaveLoadMenu,
            PauseTarget::NewSettings,
            PauseTarget::ServiceMenu,
            PauseTarget::SocialMedia,
            PauseTarget::AudioMenu,
            PauseTarget::FavorMenu,
            PauseTarget::IdeasMenu,
            PauseTarget::Tutorials,
            PauseTarget::PassTime,
            PauseTarget::Schedule,
            PauseTarget::TaskList,
            PauseTarget::Stats,
            PauseTarget::SchemesSubMenu,
            PauseTarget::LoadingScreen,
            PauseTarget::ControlMenu,
            PauseTarget::SchemesMenu,
            PauseTarget::StudentInfo,
            PauseTarget::DropsMenu,
        ]
        .into_iter()
        .map(|target| active(target, false))
        .collect();
        commands.push(active(PauseTarget::MainMenu, true));
        commands
    }

    /// Port of `HasActiveChildren` (0x06001ebc). Each element is one child's
    /// `gameObject.activeInHierarchy` snapshot.
    pub fn has_active_children(active_in_hierarchy: &[bool]) -> bool {
        active_in_hierarchy.iter().any(|active| *active)
    }
}
