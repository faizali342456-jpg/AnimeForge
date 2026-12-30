//! Core data model for AnimeForge.

pub mod project;
pub mod timeline;

pub use project::{AnimeForgeProject, ProjectSettings};
pub use timeline::{Clip, ClipKind, Timeline, Track, TrackKind};
