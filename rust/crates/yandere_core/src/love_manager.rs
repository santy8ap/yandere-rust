//! Engine-independent port of `LoveManagerScript.cs`.
//!
//! Manages the romantic subplot: suitor selection, confession events,
//! holding-hands cutscenes, and proximity warnings around the myth tree.
//! Unity-specific rendering (hearts, particle systems, character animation)
//! is intentionally omitted; the engine layer handles those.

use serde::{Deserialize, Serialize};

use crate::enums::NotificationType;
use crate::globals::{date_globals, dating_globals, game_globals, student_globals};

/// ID del pretendiente (suitor) por defecto.
const DEFAULT_SUITOR_ID: i32 = 28;
/// ID de la rival por defecto.
const DEFAULT_RIVAL_ID: i32 = 30;
/// ID de Senpai (Taro).
const SENPAI_ID: i32 = 1;

/// Estado del gestor de relaciones románticas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoveManager {
    /// Fase actual del sistema de confesión (1 = inicial, etc.).
    pub phase: i32,
    /// ID del estudiante suitor.
    pub suitor_id: i32,
    /// ID de la estudiante rival.
    pub rival_id: i32,
    /// Progreso del suitor (0 = ninguno, 2 = pareja, etc.).
    pub suitor_progress: i32,
    /// Número total de objetivos (rivales).
    pub total_targets: i32,
    /// Si el jugador está esperando a que comience la confesión.
    pub waiting_to_confess: bool,
    /// Si se debe confesar al suitor (en lugar de a Senpai).
    pub confess_to_suitor: bool,
    /// Si suitor y rival están tomados de la mano.
    pub holding_hands: bool,
    /// Si la rival está esperando.
    pub rival_waiting: bool,
    /// Si se dejó una nota.
    pub left_note: bool,
    /// Si la pareja ha sido cortejada.
    pub courted: bool,
    /// Temporizador de advertencia de proximidad (segundos).
    pub proximity_warning_timer: f32,
    /// Límite de ángulo para la detección de proximidad.
    pub angle_limit: f32,
    /// Personalización del suitor.
    pub custom_suitor: CustomSuitor,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSuitor {
    pub enabled: bool,
    pub accessory: i32,
    pub eyewear: i32,
    pub jewelry: i32,
    pub hair: i32,
    pub black: bool,
    pub tan: bool,
}

impl Default for CustomSuitor {
    fn default() -> Self {
        Self {
            enabled: false,
            accessory: 0,
            eyewear: 0,
            jewelry: 0,
            hair: 0,
            black: false,
            tan: false,
        }
    }
}

impl Default for LoveManager {
    fn default() -> Self {
        Self {
            phase: 1,
            suitor_id: DEFAULT_SUITOR_ID,
            rival_id: DEFAULT_RIVAL_ID,
            suitor_progress: 0,
            total_targets: 0,
            waiting_to_confess: false,
            confess_to_suitor: false,
            holding_hands: false,
            rival_waiting: false,
            left_note: false,
            courted: false,
            proximity_warning_timer: 0.0,
            angle_limit: 45.0,
            custom_suitor: CustomSuitor::default(),
        }
    }
}

impl LoveManager {
    /// Crea una nueva instancia basada en la semana actual y los globals.
    pub fn new() -> Self {
        let mut mgr = Self::default();
        let week = date_globals::week();

        if week > 10 {
            return mgr; // Desactivado después de la semana 10.
        }

        mgr.suitor_progress = dating_globals::suitor_progress();
        mgr.custom_suitor.accessory = student_globals::custom_suitor_accessory();
        mgr.custom_suitor.eyewear = student_globals::custom_suitor_eyewear();
        mgr.custom_suitor.jewelry = student_globals::custom_suitor_jewelry();
        mgr.custom_suitor.black = student_globals::custom_suitor_black();
        mgr.custom_suitor.hair = student_globals::custom_suitor_hair();
        mgr.custom_suitor.tan = student_globals::custom_suitor_tan();
        mgr.custom_suitor.enabled = student_globals::custom_suitor();

        if game_globals::eighties() {
            mgr.rival_id = 10 + week;
            if dating_globals::affection() >= (week as f32) * 10.0 {
                mgr.confess_to_suitor = true;
            }
        } else {
            mgr.rival_id = 10 + week;
            if dating_globals::affection() == 100.0 {
                mgr.confess_to_suitor = true;
            }
        }

        mgr
    }

    /// Comienza la confesión (llamado cuando el jugador está en posición).
    pub fn begin_confession(&mut self) {
        self.waiting_to_confess = false;
        self.left_note = false;
    }

    /// Activa el modo "tomados de la mano" entre suitor y rival.
    pub fn couple_check(&mut self) {
        if self.suitor_progress != 2 {
            return;
        }
        self.holding_hands = true;
    }

    /// Actualiza el temporizador de proximidad y retorna el tipo de notificación
    /// que debe mostrarse (si corresponde).
    pub fn update_proximity_warning(
        &mut self,
        distance_to_tree: f32,
        dt: f32,
    ) -> Option<(NotificationType, String)> {
        if !self.waiting_to_confess {
            return None;
        }

        self.proximity_warning_timer = (self.proximity_warning_timer - dt).max(0.0);

        if self.proximity_warning_timer == 0.0 {
            let (msg, ty) = if distance_to_tree < 10.0 {
                (
                    "Back away from the tree to watch the confession.".to_owned(),
                    NotificationType::Custom,
                )
            } else {
                (
                    "Approach the tree to watch the confession.".to_owned(),
                    NotificationType::Custom,
                )
            };
            self.proximity_warning_timer = 5.0;
            return Some((ty, msg));
        }

        None
    }

    /// Guarda las instrucciones del suitor en los globals.
    pub fn save_suitor_instructions(&mut self, checks: [bool; 9]) {
        student_globals::set_custom_suitor_accessory(self.custom_suitor.accessory);
        student_globals::set_custom_suitor_eyewear(self.custom_suitor.eyewear);
        student_globals::set_custom_suitor_jewelry(self.custom_suitor.jewelry);
        student_globals::set_custom_suitor_black(self.custom_suitor.black);
        student_globals::set_custom_suitor_hair(self.custom_suitor.hair);
        student_globals::set_custom_suitor_tan(self.custom_suitor.tan);
        student_globals::set_custom_suitor(self.custom_suitor.enabled);

        for (id, checked) in (1..).zip(checks) {
            dating_globals::set_suitor_check(id, checked);
        }
    }

    /// ID de Senpai (el objetivo principal del jugador).
    pub fn senpai_id() -> i32 {
        SENPAI_ID
    }

    /// Si el sistema de confesión está activo (semana <= 10).
    pub fn is_active(&self) -> bool {
        date_globals::week() <= 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game_globals, prefs};

    #[test]
    fn default_state() {
        let mgr = LoveManager::default();
        assert_eq!(mgr.suitor_id, DEFAULT_SUITOR_ID);
        assert_eq!(mgr.rival_id, DEFAULT_RIVAL_ID);
        assert_eq!(mgr.phase, 1);
        assert!(!mgr.holding_hands);
        assert!(!mgr.waiting_to_confess);
    }

    #[test]
    fn couple_check_requires_progress_2() {
        let mut mgr = LoveManager::default();
        mgr.suitor_progress = 1;
        mgr.couple_check();
        assert!(!mgr.holding_hands);

        let mut mgr = LoveManager::default();
        mgr.suitor_progress = 2;
        mgr.couple_check();
        assert!(mgr.holding_hands);
    }

    #[test]
    fn begin_confession_resets_flags() {
        let mut mgr = LoveManager::default();
        mgr.waiting_to_confess = true;
        mgr.left_note = true;
        mgr.begin_confession();
        assert!(!mgr.waiting_to_confess);
        assert!(!mgr.left_note);
    }

    #[test]
    fn proximity_timer_decrements() {
        let mut mgr = LoveManager::default();
        mgr.waiting_to_confess = true;
        mgr.proximity_warning_timer = 3.0;

        let result = mgr.update_proximity_warning(5.0, 1.0);
        assert!(result.is_none());
        assert_eq!(mgr.proximity_warning_timer, 2.0);
    }

    #[test]
    fn proximity_notification_at_zero() {
        let mut mgr = LoveManager::default();
        mgr.waiting_to_confess = true;
        mgr.proximity_warning_timer = 0.0;

        let result = mgr.update_proximity_warning(5.0, 0.0);
        assert!(result.is_some());
        let (ty, msg) = result.unwrap();
        assert_eq!(ty, NotificationType::Custom);
        assert_eq!(msg, "Back away from the tree to watch the confession.");
        assert_eq!(mgr.proximity_warning_timer, 5.0);
    }

    #[test]
    fn inactive_after_week_10() {
        prefs::reset();
        game_globals::set_eighties(false);
        date_globals::set_week(11);
        let mgr = LoveManager::new();
        assert!(!mgr.is_active());
    }
}
