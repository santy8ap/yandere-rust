//! Placeholder school layout.
//!
//! `StudentScript.GetDestinations` resolves every schedule destination to a
//! `Transform` placed in the Unity SchoolScene (`StudentManager.Hangouts`,
//! `LockerPositions`, `Seats`, `LunchSpots`, ...).  That scene data has not
//! been extracted yet, so this module builds a small deterministic campus
//! with the same *kinds* of spots.  Everything else in the game only talks to
//! [`SchoolLayout::destination`], so the real positions can replace these
//! without touching the simulation.

use bevy::prelude::*;

use yandere_core::enums::ClubType;
use yandere_core::student_routine::Destination;

/// The six homerooms (`Class` in `Students.json`).
pub const CLASSES: [i32; 6] = [11, 12, 21, 22, 31, 32];

const GATE_Z: f32 = 30.0;
const LOCKER_Z: f32 = 14.0;
const BUILDING_Z: f32 = -14.0;
const ROOM_SIZE: f32 = 9.0;

/// One rectangle drawn on the ground, for orientation.
pub struct Area {
    pub name: &'static str,
    pub center: Vec3,
    pub size: Vec2,
    pub color: Color,
}

#[derive(Resource, Default)]
pub struct SchoolLayout;

/// Everything the layout needs to know about a student.
#[derive(Clone, Copy, Debug)]
pub struct StudentPlace {
    pub id: usize,
    pub class: i32,
    pub seat: i32,
    pub club: ClubType,
}

fn class_room_center(class: i32) -> Vec3 {
    let index = CLASSES.iter().position(|c| *c == class).unwrap_or(0) as f32;
    let x = (index - 2.5) * (ROOM_SIZE + 1.0);
    Vec3::new(x, 0.0, BUILDING_Z)
}

fn club_room_center(club: ClubType) -> Vec3 {
    let index = (club as i32).clamp(0, 15) as f32;
    let x = (index - 7.5) * 4.0;
    Vec3::new(x, 0.0, BUILDING_Z - ROOM_SIZE - 6.0)
}

/// A spread of points around `center`, stable per student.
fn spot(center: Vec3, id: usize, columns: usize, spacing: f32) -> Vec3 {
    let column = (id % columns) as f32 - (columns as f32 - 1.0) / 2.0;
    let row = (id / columns) as f32;
    center + Vec3::new(column * spacing, 0.0, row * spacing)
}

impl SchoolLayout {
    pub fn spawn_point(&self, id: usize) -> Vec3 {
        spot(Vec3::new(0.0, 0.0, GATE_Z + 4.0), id, 20, 1.2)
    }

    /// `StudentManager.Hangouts.List[0]`: the school gate.
    pub fn exit(&self) -> Vec3 {
        Vec3::new(0.0, 0.0, GATE_Z + 8.0)
    }

    pub fn locker(&self, id: usize) -> Vec3 {
        spot(Vec3::new(0.0, 0.0, LOCKER_Z), id, 25, 1.0)
    }

    pub fn seat(&self, class: i32, seat: i32) -> Vec3 {
        let seat = seat.max(1) as usize - 1;
        let center = class_room_center(class) + Vec3::new(0.0, 0.0, 1.0);
        spot(center, seat, 6, 1.2) - Vec3::new(0.0, 0.0, 2.0)
    }

    pub fn podium(&self, class: i32) -> Vec3 {
        class_room_center(class) - Vec3::new(0.0, 0.0, ROOM_SIZE / 2.0 - 1.0)
    }

    pub fn destination(&self, place: StudentPlace, destination: &Destination) -> Vec3 {
        let id = place.id;
        match destination {
            Destination::Spawn => self.spawn_point(id),
            Destination::Exit => self.exit(),
            Destination::Locker => self.locker(id),
            Destination::Seat | Destination::SocialSeat => self.seat(place.class, place.seat),
            Destination::Podium => self.podium(place.class),
            Destination::Hangout | Destination::Week1Hangout | Destination::Week2Hangout => {
                spot(Vec3::new(-14.0, 0.0, 2.0), id, 10, 1.8)
            }
            Destination::Stairway => spot(Vec3::new(18.0, 0.0, BUILDING_Z + 6.0), id, 4, 1.0),
            Destination::LunchSpot => spot(Vec3::new(14.0, 0.0, 0.0), id, 10, 1.5),
            Destination::Club | Destination::Practice | Destination::Lyrics => {
                spot(club_room_center(place.club), id, 3, 0.9)
            }
            Destination::Clean => class_room_center(place.class) + Vec3::new(0.0, 0.0, 3.0),
            Destination::Patrol | Destination::Guard => spot(Vec3::new(0.0, 0.0, 4.0), id, 12, 2.5),
            Destination::Sunbathe => spot(Vec3::new(-20.0, 0.0, 20.0), id, 5, 1.5),
            _ => spot(Vec3::new(0.0, 0.0, 0.0), id, 10, 1.0),
        }
    }

    pub fn areas(&self) -> Vec<Area> {
        let mut areas = vec![
            Area {
                name: "Puerta",
                center: Vec3::new(0.0, 0.0, GATE_Z + 4.0),
                size: Vec2::new(26.0, 8.0),
                color: Color::srgb(0.55, 0.55, 0.55),
            },
            Area {
                name: "Taquillas",
                center: Vec3::new(0.0, 0.0, LOCKER_Z + 1.5),
                size: Vec2::new(26.0, 5.0),
                color: Color::srgb(0.45, 0.50, 0.70),
            },
            Area {
                name: "Patio",
                center: Vec3::new(-14.0, 0.0, 6.0),
                size: Vec2::new(20.0, 12.0),
                color: Color::srgb(0.60, 0.70, 0.45),
            },
            Area {
                name: "Comedor",
                center: Vec3::new(14.0, 0.0, 4.0),
                size: Vec2::new(16.0, 12.0),
                color: Color::srgb(0.80, 0.65, 0.45),
            },
        ];
        for class in CLASSES {
            areas.push(Area {
                name: "Aula",
                center: class_room_center(class),
                size: Vec2::splat(ROOM_SIZE),
                color: Color::srgb(0.82, 0.78, 0.68),
            });
        }
        areas.push(Area {
            name: "Clubes",
            center: Vec3::new(-2.0, 0.0, BUILDING_Z - ROOM_SIZE - 6.0),
            size: Vec2::new(66.0, 5.0),
            color: Color::srgb(0.70, 0.60, 0.75),
        });
        areas
    }
}
