use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    Video,
    Audio,
    Overlay,
    Captions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipKind {
    Video,
    Audio,
    Text,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clip {
    pub id: Uuid,
    pub name: String,
    pub kind: ClipKind,
    /// Timeline position in microseconds.
    pub start_us: u64,
    /// Clip duration in microseconds.
    pub duration_us: u64,
    /// Optional source media path. Paths are stored as supplied by the user.
    pub source: Option<String>,
}

impl Clip {
    pub fn new(
        name: impl Into<String>,
        kind: ClipKind,
        start_us: u64,
        duration_us: u64,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind,
            start_us,
            duration_us,
            source: None,
        }
    }

    pub fn end_us(&self) -> u64 {
        self.start_us.saturating_add(self.duration_us)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub id: Uuid,
    pub name: String,
    pub kind: TrackKind,
    pub locked: bool,
    pub muted: bool,
    pub clips: Vec<Clip>,
}

impl Track {
    pub fn new(name: impl Into<String>, kind: TrackKind) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind,
            locked: false,
            muted: false,
            clips: Vec::new(),
        }
    }

    pub fn add_clip(&mut self, clip: Clip) -> Result<(), TimelineError> {
        if self.locked {
            return Err(TimelineError::TrackLocked);
        }
        if clip.duration_us == 0 {
            return Err(TimelineError::ZeroDuration);
        }
        self.clips.push(clip);
        self.clips.sort_by_key(|item| item.start_us);
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timeline {
    pub tracks: Vec<Track>,
}

impl Timeline {
    pub fn add_track(&mut self, track: Track) {
        self.tracks.push(track);
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TimelineError {
    #[error("cannot add a clip to a locked track")]
    TrackLocked,
    #[error("clip duration must be greater than zero")]
    ZeroDuration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_are_sorted_by_start_time() {
        let mut track = Track::new("V1", TrackKind::Video);
        track.add_clip(Clip::new("Later", ClipKind::Video, 2_000, 500)).unwrap();
        track.add_clip(Clip::new("Earlier", ClipKind::Video, 1_000, 500)).unwrap();
        assert_eq!(track.clips[0].name, "Earlier");
    }

    #[test]
    fn locked_track_rejects_clips() {
        let mut track = Track::new("Locked", TrackKind::Video);
        track.locked = true;
        let result = track.add_clip(Clip::new("Shot", ClipKind::Video, 0, 1_000));
        assert_eq!(result, Err(TimelineError::TrackLocked));
    }

    #[test]
    fn zero_duration_is_rejected() {
        let mut track = Track::new("V1", TrackKind::Video);
        let result = track.add_clip(Clip::new("Empty", ClipKind::Video, 0, 0));
        assert_eq!(result, Err(TimelineError::ZeroDuration));
    }
}
