//! Port of `PhotographyClubScript` — the photography club activities.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;
use crate::student_script::StudentScript;
use crate::enums::ClubType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PhotographyLevel {
    Amateur = 1, Novice = 2, Intermediate = 3, Advanced = 4, Professional = 5, Master = 6,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhotographyMember {
    pub student_id: usize,
    pub name: String,
    pub level: PhotographyLevel,
    pub photos_taken: usize,
    pub club_points: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Photo {
    pub id: usize,
    pub target_id: usize,
    pub target_name: String,
    pub photo_type: PhotoType,
    pub quality: f32,
    pub timestamp: f32,
    pub developed: bool,
    pub used_for_blackmail: bool,
    pub used_for_task: bool,
    pub sold_to_info_chan: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhotoType {
    Normal, PantyShot, BloodyScene, Corpse, RivalEvent,
    ClubActivity, SecretMeeting, Scandalous, Landscape,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PhotographyClub {
    pub members: Vec<PhotographyMember>,
    pub photos: Vec<Photo>,
    pub club_points: i32,
    pub club_leader_id: Option<usize>,
    pub darkroom_unlocked: bool,
    pub camera_upgraded: bool,
    pub yandere_id: Option<usize>,
    pub student_manager_id: Option<usize>,
    pub club_room_id: Option<usize>,
}

impl PhotographyClub {
    pub fn new() -> Self { Self::default() }

    pub fn join_club(&mut self, yandere: &mut YandereScript) -> bool {
        if yandere.club != ClubType::None { return false; }
        yandere.club = ClubType::Photography;
        self.members.push(PhotographyMember {
            student_id: yandere.student_id,
            name: yandere.name.clone(),
            level: PhotographyLevel::Amateur,
            photos_taken: 0,
            club_points: 0,
        });
        self.club_leader_id = Some(yandere.student_id);
        true
    }

    pub fn leave_club(&mut self, yandere: &mut YandereScript) {
        yandere.club = ClubType::None;
        self.members.retain(|m| m.student_id != yandere.student_id);
        if self.club_leader_id == Some(yandere.student_id) {
            self.club_leader_id = self.members.first().map(|m| m.student_id);
        }
    }

    pub fn take_photo(&mut self, target_id: usize, target_name: String, photo_type: PhotoType, quality: f32, current_time: f32) -> Photo {
        let photo = Photo {
            id: self.photos.len(),
            target_id, target_name, photo_type,
            quality: quality.clamp(0.0, 100.0), timestamp: current_time,
            developed: false, used_for_blackmail: false,
            used_for_task: false, sold_to_info_chan: false,
        };
        self.photos.push(photo.clone());
        if let Some(member) = self.members.iter_mut().find(|m| m.student_id == self.yandere_id.unwrap_or(0)) {
            member.photos_taken += 1;
        }
        self.club_points += self.calculate_points(photo_type, quality);
        photo
    }

    fn calculate_points(&self, photo_type: PhotoType, quality: f32) -> i32 {
        let base = match photo_type {
            PhotoType::Normal => 1, PhotoType::Landscape => 2, PhotoType::ClubActivity => 5,
            PhotoType::RivalEvent => 10, PhotoType::SecretMeeting => 20,
            PhotoType::BloodyScene => 15, PhotoType::Corpse => 25,
            PhotoType::Scandalous => 30, PhotoType::PantyShot => 10,
        };
        (base as f32 * (quality / 50.0)).ceil() as i32
    }

    pub fn develop_photo(&mut self, photo_index: usize) -> bool {
        if photo_index >= self.photos.len() { return false; }
        if !self.darkroom_unlocked { return false; }
        self.photos[photo_index].developed = true;
        true
    }

    pub fn use_for_blackmail(&mut self, photo_index: usize, _target_student_id: usize) -> bool {
        if photo_index >= self.photos.len() { return false; }
        let photo = &mut self.photos[photo_index];
        if !photo.developed || photo.used_for_blackmail { return false; }
        photo.used_for_blackmail = true;
        true
    }

    pub fn use_for_task(&mut self, photo_index: usize, _task_id: &str) -> bool {
        if photo_index >= self.photos.len() { return false; }
        let photo = &mut self.photos[photo_index];
        if photo.used_for_task { return false; }
        photo.used_for_task = true;
        true
    }

    pub fn sell_to_info_chan(&mut self, photo_index: usize, yandere: &mut YandereScript) -> i32 {
        if photo_index >= self.photos.len() { return 0; }
        let photo = &mut self.photos[photo_index];
        if photo.sold_to_info_chan { return 0; }
        let payout = match photo.photo_type {
            PhotoType::PantyShot => 20, PhotoType::BloodyScene => 50,
            PhotoType::Corpse => 100, PhotoType::Scandalous => 75,
            PhotoType::SecretMeeting => 60, PhotoType::RivalEvent => 40,
            PhotoType::ClubActivity => 10, _ => 5,
        } * photo.quality as i32 / 100;
        photo.sold_to_info_chan = true;
        yandere.add_money(payout as f32);
        payout
    }

    pub fn unlock_darkroom(&mut self) { self.darkroom_unlocked = true; }
    pub fn upgrade_camera(&mut self) { self.camera_upgraded = true; }

    pub fn get_photos_by_type(&self, photo_type: PhotoType) -> Vec<&Photo> {
        self.photos.iter().filter(|p| p.photo_type == photo_type).collect()
    }

    pub fn get_undeveloped_photos(&self) -> Vec<&Photo> {
        self.photos.iter().filter(|p| !p.developed).collect()
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn photography_club_join() {
        let mut club = PhotographyClub::new();
        let mut yandere = YandereScript::new();
        assert!(club.join_club(&mut yandere));
        assert_eq!(yandere.club, ClubType::Photography);
        assert_eq!(club.members.len(), 1);
    }

    #[test]
    fn take_photo_gains_points() {
        let mut club = PhotographyClub::new();
        let mut yandere = YandereScript::new();
        club.join_club(&mut yandere);
        let _photo = club.take_photo(1, "Test".into(), PhotoType::Normal, 50.0, 8.0);
        assert_eq!(club.club_points, 1);
    }
}