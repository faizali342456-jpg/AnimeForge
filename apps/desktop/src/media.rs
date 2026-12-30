//! Local media probing and thumbnail extraction through the FFmpeg command-line tools.
use serde::Deserialize;
use std::{path::{Path, PathBuf}, process::Command};

#[derive(Debug, Clone, Default)]
pub struct MediaInfo {
    pub duration_us: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub has_video: bool,
    pub has_audio: bool,
    pub thumbnail: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct ProbeOutput {
    #[serde(default)]
    format: ProbeFormat,
    #[serde(default)]
    streams: Vec<ProbeStream>,
}
#[derive(Debug, Default, Deserialize)]
struct ProbeFormat { duration: Option<String> }
#[derive(Debug, Deserialize)]
struct ProbeStream {
    codec_type: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

pub fn ffmpeg_available() -> bool {
    Command::new("ffmpeg").arg("-version").output().map(|o| o.status.success()).unwrap_or(false)
        && Command::new("ffprobe").arg("-version").output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn probe(path: &Path) -> Result<MediaInfo, String> {
    let output = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration:stream=codec_type,width,height", "-of", "json"])
        .arg(path).output().map_err(|e| format!("Could not launch ffprobe: {e}. Install FFmpeg and add it to PATH."))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let data: ProbeOutput = serde_json::from_slice(&output.stdout).map_err(|e| format!("Invalid ffprobe output: {e}"))?;
    let duration_us = data.format.duration.as_deref().and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| (v * 1_000_000.0) as u64).unwrap_or(0);
    let video = data.streams.iter().find(|s| s.codec_type.as_deref() == Some("video"));
    Ok(MediaInfo {
        duration_us,
        width: video.and_then(|s| s.width),
        height: video.and_then(|s| s.height),
        has_video: video.is_some(),
        has_audio: data.streams.iter().any(|s| s.codec_type.as_deref() == Some("audio")),
        thumbnail: None,
    })
}

pub fn make_thumbnail(path: &Path, cache_dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(cache_dir).map_err(|e| format!("Cannot create thumbnail cache: {e}"))?;
    let key = format!("{:x}", md5::compute(path.to_string_lossy().as_bytes()));
    let target = cache_dir.join(format!("{key}.jpg"));
    if target.exists() { return Ok(target); }
    let output = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-ss", "1", "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-vf", "scale=480:270:force_original_aspect_ratio=decrease,pad=480:270:(ow-iw)/2:(oh-ih)/2", "-q:v", "3"])
        .arg(&target).output()
        .map_err(|e| format!("Could not launch ffmpeg: {e}. Install FFmpeg and add it to PATH."))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(target)
}
