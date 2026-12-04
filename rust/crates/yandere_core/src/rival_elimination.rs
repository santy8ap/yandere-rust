//! Rival elimination methods ported from C# scripts.

use serde::{Deserialize, Serialize};
use crate::enums::{PersonaType, ClubType};
use crate::yandere_script::YandereScript;
use crate::task_manager::TaskManager;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RivalEliminationMethod {
    Murder, Poison, Electrocution, Drowning, PushFromRoof, Kidnapping,
    Expulsion, Matchmaking, BefriendBetray, Sabotage, Suicide, Framing, Accident,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EliminationRequirements {
    pub method: RivalEliminationMethod,
    pub required_items: Vec<String>,
    pub required_abilities: Vec<String>,
    pub required_club: Option<ClubType>,
    pub required_stats: Vec<(String, f32)>,
    pub difficulty: u8,
    pub time_required: f32,
    pub stealth_required: bool,
    pub witnesses_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EliminationResult {
    pub success: bool,
    pub method: RivalEliminationMethod,
    pub evidence_left: bool,
    pub witnesses: usize,
    pub sanity_loss: f32,
    pub reputation_change: f32,
    pub time_taken: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SabotageOpportunity {
    pub name: String,
    pub description: String,
    pub location: String,
    pub required_items: Vec<String>,
    pub time_window: (f32, f32),
    pub completed: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RivalEliminationManager {
    pub rival_name: String,
    pub rival_id: usize,
    pub eliminated: bool,
    pub elimination_method: Option<RivalEliminationMethod>,
    pub elimination_time: Option<f32>,
    pub completed_steps: Vec<String>,
    pub sabotage_opportunities: Vec<SabotageOpportunity>,
    pub events_triggered: Vec<String>,
}

impl RivalEliminationManager {
    pub fn new(rival_name: String, rival_id: usize) -> Self {
        let mut m = Self { rival_name, rival_id, eliminated: false, ..Default::default() };
        m.sabotage_opportunities = vec![
            SabotageOpportunity { name: "Vending Machine".into(), description: "Electrocute rival".into(), location: "Cafeteria".into(), required_items: vec!["Wrench".into(), "Electrical Tape".into()], time_window: (12.5, 13.5), completed: false },
            SabotageOpportunity { name: "Air Conditioner".into(), description: "Drop AC on rival".into(), location: "Rival's Classroom".into(), required_items: vec!["Wrench".into()], time_window: (8.0, 8.5), completed: false },
        ];
        m
    }

    pub fn is_method_available(&self, method: RivalEliminationMethod, yandere: &YandereScript) -> bool {
        if self.eliminated { return false; }
        let req = Self::get_requirements(method);
        for item in &req.required_items { if !yandere.inventory.contains(item) { return false; } }
        if let Some(club) = req.required_club { if yandere.club != club { return false; } }
        for (stat, min_value) in &req.required_stats {
            let value = match stat.as_str() { "strength" => yandere.strength as f32, "sanity" => yandere.sanity, "reputation" => yandere.reputation.value(), _ => 0.0 };
            if value < *min_value { return false; }
        }
        true
    }

    pub fn get_requirements(method: RivalEliminationMethod) -> EliminationRequirements {
        match method {
            RivalEliminationMethod::Murder => EliminationRequirements { method, required_items: vec!["Weapon".into()], required_abilities: vec![], required_club: None, required_stats: vec![("strength".into(), 2.0)], difficulty: 2, time_required: 0.5, stealth_required: true, witnesses_allowed: false },
            RivalEliminationMethod::Poison => EliminationRequirements { method, required_items: vec!["Poison".into()], required_abilities: vec!["Poison Crafting".into()], required_club: None, required_stats: vec![("intelligence".into(), 2.0)], difficulty: 3, time_required: 1.0, stealth_required: true, witnesses_allowed: false },
            RivalEliminationMethod::Electrocution => EliminationRequirements { method, required_items: vec!["Wire".into(), "Water".into()], required_abilities: vec![], required_club: None, required_stats: vec![("intelligence".into(), 1.0)], difficulty: 3, time_required: 1.5, stealth_required: true, witnesses_allowed: false },
            RivalEliminationMethod::Kidnapping => EliminationRequirements { method, required_items: vec!["Tranquilizer".into(), "Rope".into()], required_abilities: vec!["Mind Break".into()], required_club: None, required_stats: vec![("strength".into(), 3.0)], difficulty: 5, time_required: 3.0, stealth_required: true, witnesses_allowed: false },
            RivalEliminationMethod::Expulsion => EliminationRequirements { method, required_items: vec!["Evidence".into()], required_abilities: vec![], required_club: None, required_stats: vec![("reputation".into(), 33.33)], difficulty: 2, time_required: 2.0, stealth_required: false, witnesses_allowed: true },
            RivalEliminationMethod::Matchmaking => EliminationRequirements { method, required_items: vec!["Suitor Info".into()], required_abilities: vec!["Matchmaking".into()], required_club: None, required_stats: vec![("charisma".into(), 2.0)], difficulty: 3, time_required: 2.0, stealth_required: false, witnesses_allowed: true },
            RivalEliminationMethod::BefriendBetray => EliminationRequirements { method, required_items: vec!["Friendship Bracelet".into()], required_abilities: vec![], required_club: None, required_stats: vec![("charisma".into(), 3.0)], difficulty: 4, time_required: 3.0, stealth_required: false, witnesses_allowed: true },
            RivalEliminationMethod::Sabotage => EliminationRequirements { method, required_items: vec!["Tool".into()], required_abilities: vec![], required_club: None, required_stats: vec![("intelligence".into(), 2.0)], difficulty: 3, time_required: 1.0, stealth_required: true, witnesses_allowed: false },
            RivalEliminationMethod::Suicide => EliminationRequirements { method, required_items: vec![], required_abilities: vec!["Mind Break".into()], required_club: None, required_stats: vec![("reputation".into(), -33.33)], difficulty: 4, time_required: 2.0, stealth_required: true, witnesses_allowed: false },
            _ => EliminationRequirements { method, required_items: vec![], required_abilities: vec![], required_club: None, required_stats: vec![], difficulty: 5, time_required: 5.0, stealth_required: true, witnesses_allowed: false },
        }
    }

    pub fn attempt_elimination(&mut self, method: RivalEliminationMethod, yandere: &mut YandereScript, _student_manager: &TaskManager) -> EliminationResult {
        if !self.is_method_available(method, yandere) {
            return EliminationResult { success: false, method, evidence_left: false, witnesses: 0, sanity_loss: 0.0, reputation_change: 0.0, time_taken: 0.0 };
        }
        let req = Self::get_requirements(method);
        let mut result = EliminationResult { success: true, method, evidence_left: false, witnesses: 0, sanity_loss: req.difficulty as f32 * 5.0, reputation_change: 0.0, time_taken: req.time_required };
        match method {
            RivalEliminationMethod::Murder => { yandere.kills_today += 1; yandere.kills_total += 1; yandere.add_bloodiness(50.0); yandere.lose_sanity(result.sanity_loss); result.evidence_left = true; }
            RivalEliminationMethod::Poison => { yandere.lose_sanity(result.sanity_loss * 0.5); }
            RivalEliminationMethod::Electrocution | RivalEliminationMethod::Drowning => { yandere.add_bloodiness(10.0); yandere.lose_sanity(result.sanity_loss * 0.7); }
            RivalEliminationMethod::Kidnapping => { yandere.lose_sanity(result.sanity_loss * 1.5); }
            RivalEliminationMethod::Expulsion => { yandere.reputation.apply(10.0); }
            RivalEliminationMethod::Matchmaking | RivalEliminationMethod::BefriendBetray => { yandere.reputation.apply(5.0); }
            RivalEliminationMethod::Sabotage => { yandere.lose_sanity(result.sanity_loss * 0.3); }
            RivalEliminationMethod::Suicide => { yandere.lose_sanity(result.sanity_loss); }
            _ => {}
        }
        if result.success { self.eliminated = true; self.elimination_method = Some(method); self.elimination_time = Some(req.time_required); self.completed_steps.push(format!("{:?}", method)); }
        result
    }

    pub fn complete_sabotage(&mut self, sabotage_name: &str) -> bool {
        if let Some(s) = self.sabotage_opportunities.iter_mut().find(|s| s.name == sabotage_name) { s.completed = true; self.events_triggered.push(format!("Sabotage: {}", sabotage_name)); true } else { false }
    }

    pub fn get_available_sabotages(&self, current_hour: f32) -> Vec<&SabotageOpportunity> {
        self.sabotage_opportunities.iter().filter(|s| !s.completed && current_hour >= s.time_window.0 && current_hour <= s.time_window.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elimination_requires_items() {
        let manager = RivalEliminationManager::new("Osana".into(), 1);
        let mut yandere = YandereScript::new();
        assert!(!manager.is_method_available(RivalEliminationMethod::Poison, &yandere));
        yandere.inventory.push("Poison".into());
        assert!(!manager.is_method_available(RivalEliminationMethod::Poison, &yandere));
    }
}