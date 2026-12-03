//! One DDR song from level load through the final gameplay frame.
//! The caller supplies audio observations and note positions, applies playback commands,
//! and handles menus, presentation, and persistence.

use super::{realtime_wait::RealtimeWait, Endcard, FrameJudgements, LevelPoints, NotePosition};
use crate::{enums::DDRFinishStatus, small_types::GameState};

/// Audio source observations at the beginning of a gameplay frame, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioFrame {
    pub time: f32,
    pub length: f32,
    pub is_playing: bool,
}

#[derive(Debug, PartialEq)]
pub enum SongEnd {
    Complete(Endcard),
    Failed,
}

#[derive(Debug, PartialEq)]
pub struct PlaybackFrame {
    pub judgements: FrameJudgements,
    /// Pitch to apply to the audio source.
    pub pitch: f32,
    /// Seek to the end of the clip on this frame.
    pub seek_to_end: bool,
    /// Stop playback with this result. Emitted only on the final frame.
    pub end: Option<SongEnd>,
}

/// Gameplay during the realtime delay between loading a level and starting its clip.
///
/// On a typical frame, call [`Self::update`] with the current audio source time, then
/// [`Self::poll_start`] with monotonic realtime. The two calls can be scheduled
/// independently. Both take the scaled frame delta in seconds. When the poll returns
/// a [`StartedSong`], apply its audio commands and call [`SongPlayback::tick`] on
/// the next gameplay frame.
#[derive(Debug)]
pub struct SongPreroll {
    playback: Option<SongPlayback>,
    clip_length: f32,
    wait: RealtimeWait,
}

/// Select the loaded clip, seek to zero and start playback. Then apply `pitch`
/// and seek to the clip's end if `seek_to_end` is set.
#[derive(Debug)]
pub struct StartedSong {
    pub playback: SongPlayback,
    pub pitch: f32,
    pub seek_to_end: bool,
}

impl SongPreroll {
    /// Loads the chart and records its original note counts for the endcard.
    pub fn new(tracks: [Vec<NotePosition>; 4], points: LevelPoints, clip_length: f32) -> Self {
        Self {
            playback: Some(SongPlayback::new(tracks, points)),
            clip_length,
            wait: RealtimeWait::new(0.2),
        }
    }

    /// The live gameplay state while waiting to start the clip.
    pub fn state(&self) -> Option<&GameState> {
        self.playback.as_ref().map(|song| &song.state)
    }

    /// The remaining notes, whose local Y positions can change before each update.
    pub fn tracks_mut(&mut self) -> Option<&mut [Vec<NotePosition>; 4]> {
        self.playback.as_mut().map(|song| &mut song.tracks)
    }

    /// Judges input and expiry against the old source's observed time, even when
    /// stopped, then drains health. Failure is first checked when the clip starts.
    pub fn update(
        &mut self,
        pressed: [bool; 4],
        offset_y: f32,
        source_time: f32,
        delta_time: f32,
    ) -> Option<FrameJudgements> {
        let song = self.playback.as_mut()?;
        Some(song.judge_and_drain(pressed, offset_y, source_time, delta_time))
    }

    /// The first poll samples realtime to set the deadline 0.2 seconds ahead.
    /// Each poll, including the first, samples again to check the deadline. A
    /// frame-clock adapter can pass `|| now` to use one timestamp throughout.
    /// When the wait elapses, transfer the session once and check failure at clip time zero.
    pub fn poll_start(
        &mut self,
        realtime: impl FnMut() -> f32,
        delta_time: f32,
    ) -> Option<StartedSong> {
        self.playback.as_ref()?;
        if !self.wait.elapsed(realtime) {
            return None;
        }
        let mut playback = self.playback.take()?;
        let seek_to_end = playback.advance_failure(0.0, self.clip_length, delta_time);
        Some(StartedSong {
            pitch: playback.pitch,
            playback,
            seek_to_end,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Flow {
    Watching,
    Slowing,
    WaitingForStop,
    Finished,
}

#[derive(Debug)]
pub struct SongPlayback {
    pub state: GameState,
    /// Remaining notes. The caller can update their local Y positions before each tick.
    pub tracks: [Vec<NotePosition>; 4],
    points: LevelPoints,
    original_counts: [usize; 4],
    pitch: f32,
    flow: Flow,
}

impl SongPlayback {
    /// Starts a session just after the caller starts the song's audio.
    pub fn new(tracks: [Vec<NotePosition>; 4], points: LevelPoints) -> Self {
        Self {
            state: GameState::new(),
            original_counts: tracks.each_ref().map(Vec::len),
            tracks,
            points,
            pitch: 1.0,
            flow: Flow::Watching,
        }
    }

    /// Judges notes and drains health before checking for song end. A pitch change
    /// made during this frame takes effect for the next frame's end check.
    /// After the final frame, subsequent calls return `None` without advancing play.
    pub fn tick(
        &mut self,
        pressed: [bool; 4],
        offset_y: f32,
        audio: AudioFrame,
        delta_time: f32,
    ) -> Option<PlaybackFrame> {
        if self.flow == Flow::Finished {
            return None;
        }
        let judgements = self.judge_and_drain(pressed, offset_y, audio.time, delta_time);
        let (end, seek_to_end) =
            if !audio.is_playing || (self.state.health <= 0.0 && self.pitch < 0.01) {
                self.flow = Flow::Finished;
                let end = match self.state.finish_status {
                    DDRFinishStatus::Complete => {
                        SongEnd::Complete(self.state.endcard(&self.original_counts, &self.points))
                    }
                    DDRFinishStatus::Failed => SongEnd::Failed,
                };
                (Some(end), false)
            } else {
                (
                    None,
                    self.advance_failure(audio.time, audio.length, delta_time),
                )
            };
        Some(PlaybackFrame {
            judgements,
            pitch: self.pitch,
            seek_to_end,
            end,
        })
    }

    fn judge_and_drain(
        &mut self,
        pressed: [bool; 4],
        offset_y: f32,
        source_time: f32,
        delta_time: f32,
    ) -> FrameJudgements {
        let judgements = self.state.judge_frame(
            &mut self.tracks,
            pressed,
            offset_y,
            source_time,
            &self.points,
        );
        self.state.health = (self.state.health - delta_time).clamp(0.0, 100.0);
        judgements
    }

    /// Returns whether this step reached zero pitch and needs a seek to the clip's end.
    fn advance_failure(&mut self, song_time: f32, clip_length: f32, delta_time: f32) -> bool {
        if self.flow == Flow::Watching {
            if song_time < clip_length {
                if self.state.health <= 0.0 {
                    self.state.finish_status = DDRFinishStatus::Failed;
                    self.flow = Flow::Slowing;
                }
            } else {
                self.flow = Flow::WaitingForStop;
            }
        }

        if self.flow == Flow::Slowing && self.pitch > 0.0 {
            let step = 0.2 * delta_time;
            self.pitch = if step >= self.pitch {
                0.0
            } else {
                self.pitch - step
            };
            if self.pitch == 0.0 {
                self.flow = Flow::WaitingForStop;
                return true;
            }
        }
        false
    }
}
