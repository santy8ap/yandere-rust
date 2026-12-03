//! Level selection, song playback, scoring, and results for the DDR minigame.

pub mod level_select;
pub mod playback;
pub mod prompt;
mod realtime_wait;
pub mod results;

use crate::{
    enums::{DDRFinishStatus, DDRRating},
    math::{clamp01, Color},
    small_types::GameState,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotePosition {
    pub time: f32,
    pub local_y: f32,
}

/// Rates the earliest remaining note by its vertical distance from the target.
pub fn rate_press(offset_y: f32, track: &[NotePosition]) -> Option<DDRRating> {
    judge_press(offset_y, track).map(|(_, rating)| rating)
}

fn earliest_index(track: &[NotePosition]) -> Option<usize> {
    let mut notes = track.iter().enumerate();
    let (mut earliest, _) = notes.next()?;
    for (index, note) in notes {
        // Single.CompareTo sorts NaN before every numeric time.
        let earliest_time = track[earliest].time;
        if note.time < earliest_time || (note.time.is_nan() && !earliest_time.is_nan()) {
            earliest = index;
        }
    }
    Some(earliest)
}

fn judge_press(offset_y: f32, track: &[NotePosition]) -> Option<(usize, DDRRating)> {
    let index = earliest_index(track)?;
    let rating = match offset_y - track[index].local_y {
        -130.0..-30.0 => DDRRating::Ok,
        -30.0..30.0 => DDRRating::Perfect,
        30.0..50.0 => DDRRating::Great,
        50.0..65.0 => DDRRating::Good,
        65.0..75.0 => DDRRating::Ok,
        75.0..130.0 => DDRRating::Early,
        _ => DDRRating::Miss,
    };
    Some((index, rating))
}

/// Signed point values configured for a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelPoints {
    pub perfect: i32,
    pub great: i32,
    pub good: i32,
    pub ok: i32,
    pub miss: i32,
    pub early: i32,
}

/// Press and expiry results for the four lanes of one gameplay frame.
#[derive(Debug, PartialEq, Eq)]
pub struct FrameJudgements {
    /// A rating for each judged press. Untapped, empty, or failed-state lanes yield `None`.
    pub presses: [Option<DDRRating>; 4],
    /// Index of the lane whose earliest note was removed by expiry, if any.
    pub expired_track: Option<usize>,
}

/// Text and rank color displayed at the end of a DDR level.
#[derive(Clone, Debug, PartialEq)]
pub struct Endcard {
    pub score_text: String,
    pub rank: &'static str,
    pub rank_color: Color,
    pub longest_combo_text: String,
}

impl GameState {
    /// Judges the tapped lanes in index order, using their current local Y positions and
    /// the target's `offset_y`. Empty lanes ignore presses. Each judged press updates
    /// the combo and rating count, starting missing counts at zero, and applies `points`.
    /// Every press except a Miss removes the judged note.
    ///
    /// After presses, the first lane containing a note more than 0.05 seconds behind
    /// `song_time` loses its earliest note. This applies Miss points and resets the combo.
    /// A failed game skips presses and still processes expiry. Surviving notes retain
    /// their positions and order.
    pub fn judge_frame(
        &mut self,
        tracks: &mut [Vec<NotePosition>; 4],
        pressed: [bool; 4],
        offset_y: f32,
        song_time: f32,
        points: &LevelPoints,
    ) -> FrameJudgements {
        let mut presses = [None; 4];
        if self.finish_status != DDRFinishStatus::Failed {
            for (lane, track) in tracks.iter_mut().enumerate() {
                if !pressed[lane] {
                    continue;
                }
                let Some((index, rating)) = judge_press(offset_y, track) else {
                    continue;
                };
                presses[lane] = Some(rating);
                self.assign_points(rating, points);
                let count = self.ratings.entry(rating).or_default();
                *count = count.wrapping_add(1);
                if matches!(rating, DDRRating::Miss | DDRRating::Early) {
                    self.combo = 0;
                } else {
                    self.combo = self.combo.wrapping_add(1);
                    self.longest_combo = self.longest_combo.max(self.combo);
                }
                if rating != DDRRating::Miss {
                    track.remove(index);
                }
            }
        }

        let expired_track = tracks
            .iter()
            .position(|track| track.iter().any(|note| note.time - song_time < -0.05_f32));
        if let Some(lane) = expired_track {
            let track = &mut tracks[lane];
            let index = earliest_index(track).expect("a lane with an expired note is nonempty");
            track.remove(index);
            self.assign_points(DDRRating::Miss, points);
            self.combo = 0;
        }
        FrameJudgements {
            presses,
            expired_track,
        }
    }

    /// Applies the rating's point value to health and, for a scored hit, to score.
    pub fn assign_points(&mut self, rating: DDRRating, points: &LevelPoints) {
        let delta = match rating {
            DDRRating::Perfect => points.perfect,
            DDRRating::Great => points.great,
            DDRRating::Good => points.good,
            DDRRating::Ok => points.ok,
            DDRRating::Miss => points.miss,
            DDRRating::Early => points.early,
        };
        if rating != DDRRating::Miss {
            self.score = self.score.wrapping_add(delta);
        }
        self.health += delta as f32;
    }

    /// Builds the endcard using each track's original note count, before judged
    /// and expired notes are removed during play.
    pub fn endcard(&self, original_note_counts: &[usize], points: &LevelPoints) -> Endcard {
        let max_score = original_note_counts.iter().fold(0_i32, |total, &count| {
            total.wrapping_add((count as i32).wrapping_mul(points.perfect))
        });
        let percent = (self.score as f32 / max_score as f32) * 100.0;
        let rank = match percent {
            100.0.. => "S+",
            95.0.. => "S",
            80.0.. => "A",
            75.0.. => "B",
            50.0.. => "C",
            30.0.. => "D",
            _ => "F",
        };

        let t = clamp01(percent / 100.0);
        // Unity interpolates even identical channels, so NaN reaches blue and alpha too.
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Endcard {
            score_text: format!("Score: {}", self.score),
            rank,
            rank_color: Color::new(
                lerp(1.0, 0.0),
                lerp(0.0, 1.0),
                lerp(0.0, 0.0),
                lerp(1.0, 1.0),
            ),
            longest_combo_text: format!("Biggest combo: {}", self.longest_combo),
        }
    }
}
