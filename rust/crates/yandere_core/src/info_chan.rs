//! Port of `InfoChanScript` / `InfoChanWindowScript` — the information broker system.
//!
//! The original handles selling information, panty shots, tasks, and favors.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;
use crate::student_script::StudentScript;
use crate::task_manager::TaskManager;

/// Type of information sold by Info-chan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfoType {
    StudentInfo,
    Schedule,
    Secret,
    PantyShot,
    Task,
    Favor,
    Blackmail,
    TestAnswers,
    ExamSchedule,
}

/// Info-chan service result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoPurchaseResult {
    pub success: bool,
    pub info_type: InfoType,
    pub target_id: usize,
    pub cost: i32,
    pub description: String,
}

/// InfoChan — the information broker.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InfoChan {
    pub panty_shots_sold: usize,
    pub info_sold: usize,
    pub tasks_completed: usize,
    pub favors_owed: i32,
    pub reputation: i32,
    pub available_info: Vec<InfoListing>,
    pub yandere_id: Option<usize>,
    pub student_manager_id: Option<usize>,
    pub task_manager_id: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InfoListing {
    pub info_type: InfoType,
    pub target_id: usize,
    pub description: String,
    pub cost: i32,
    pub unlocked: bool,
}

impl InfoChan {
    pub fn new() -> Self {
        let mut info = Self::default();
        info.setup_default_listings();
        info
    }

    fn setup_default_listings(&mut self) {
        self.available_info = vec![
            InfoListing { info_type: InfoType::StudentInfo, target_id: 1, description: "Basic student profile".into(), cost: 5, unlocked: true },
            InfoListing { info_type: InfoType::Schedule, target_id: 1, description: "Daily schedule".into(), cost: 10, unlocked: true },
            InfoListing { info_type: InfoType::Secret, target_id: 1, description: "Dark secret".into(), cost: 50, unlocked: false },
            InfoListing { info_type: InfoType::PantyShot, target_id: 1, description: "Panty shot".into(), cost: 20, unlocked: true },
        ];
    }

    /// Purchase information.
    pub fn purchase_info(&mut self, listing_index: usize, yandere: &mut YandereScript) -> InfoPurchaseResult {
        if listing_index >= self.available_info.len() {
            return InfoPurchaseResult { success: false, info_type: InfoType::StudentInfo, target_id: 0, cost: 0, description: "Invalid listing".into() };
        }
        let listing = self.available_info[listing_index].clone();
        if !listing.unlocked {
            return InfoPurchaseResult { success: false, info_type: listing.info_type, target_id: listing.target_id, cost: listing.cost, description: "Info not unlocked".into() };
        }
        if yandere.money < listing.cost as f32 {
            return InfoPurchaseResult { success: false, info_type: listing.info_type, target_id: listing.target_id, cost: listing.cost, description: "Not enough money".into() };
        }
        yandere.money -= listing.cost as f32;
        self.info_sold += 1;
        if listing.info_type == InfoType::PantyShot {
            self.panty_shots_sold += 1;
        }
        InfoPurchaseResult { success: true, info_type: listing.info_type, target_id: listing.target_id, cost: listing.cost, description: listing.description }
    }

    /// Sell panty shot for money.
    pub fn sell_panty_shot(&mut self, _student_id: usize, yandere: &mut YandereScript) -> i32 {
        let payout = 20;
        yandere.add_money(payout as f32);
        self.panty_shots_sold += 1;
        payout
    }

    /// Complete a task for Info-chan.
    pub fn complete_task(&mut self, _task_id: &str, yandere: &mut YandereScript) {
        self.tasks_completed += 1;
        yandere.add_money(100.0);
        self.reputation += 10;
    }

    /// Get a favor (costs reputation).
    pub fn get_favor(&mut self, yandere: &mut YandereScript) -> bool {
        if yandere.reputation.value() < 10.0 { return false; }
        yandere.reputation.apply(-10.0);
        self.favors_owed += 1;
        true
    }

    /// Use a favor.
    pub fn use_favor(&mut self) -> bool {
        if self.favors_owed > 0 {
            self.favors_owed -= 1;
            true
        } else { false }
    }

    /// Unlock new info listing.
    pub fn unlock_info(&mut self, target_id: usize, info_type: InfoType, cost: i32, description: String) {
        self.available_info.push(InfoListing { info_type, target_id, description, cost, unlocked: true });
    }

    pub fn get_available_listings(&self) -> &[InfoListing] {
        &self.available_info
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn info_chan_purchase() {
        let mut info_chan = InfoChan::new();
        let mut yandere = YandereScript::new();
        yandere.money = 100.0;
        let result = info_chan.purchase_info(0, &mut yandere);
        assert!(result.success);
        assert_eq!(result.cost, 5);
        assert_eq!(yandere.money, 95.0);
    }
}