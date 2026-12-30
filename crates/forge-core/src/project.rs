use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::timeline::Timeline;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pub audio_sample_rate: u32,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps_num: 30,
            fps_den: 1,
            audio_sample_rate: 48_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimeForgeProject {
    pub id: Uuid,
    pub name: String,
    pub settings: ProjectSettings,
    pub timeline: Timeline,
}

impl AnimeForgeProject {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            settings: ProjectSettings::default(),
            timeline: Timeline::default(),
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(source: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_has_full_hd_defaults() {
        let project = AnimeForgeProject::new("First Edit");
        assert_eq!(project.settings.width, 1920);
        assert_eq!(project.settings.height, 1080);
        assert_eq!(project.settings.fps_num, 30);
    }

    #[test]
    fn project_round_trips_through_json() {
        let project = AnimeForgeProject::new("Round trip");
        let json = project.to_json_pretty().unwrap();
        let restored = AnimeForgeProject::from_json(&json).unwrap();
        assert_eq!(project, restored);
    }
}
