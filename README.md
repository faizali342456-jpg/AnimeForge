# AnimeForge

A free, local-first Rust desktop editor for anime edits, manga-panel edits, AMVs, and short-form videos.

## Current build

The editor shell currently provides a dark native UI, media import, multitrack timeline, clip selection, title/image placeholders, and project save/open.

### Local media engine

- Uses `ffprobe` to read actual media duration, video dimensions, and audio/video stream presence.
- Uses `ffmpeg` to extract cached JPEG thumbnails for imported video and image assets.
- Shows a selected asset's thumbnail and basic metadata in the preview monitor.
- Keeps a five-second fallback when probing is unavailable or fails.

Install FFmpeg (both `ffmpeg` and `ffprobe`) and add its `bin` directory to PATH. AnimeForge invokes the local command-line tools; it does not download media or send files to a cloud service.

**Not implemented yet:** continuous video playback, audio playback, draggable/trim-editable clips, effects, and final timeline rendering/export. The preview currently displays a still thumbnail, not moving video.

## Build

Install the stable Rust toolchain and platform build tools, then run:

```bash
cargo test --workspace
cargo run -p animeforge-desktop
```

## Principles

- Free and local-first; no required paid subscription.
- Rust core and modular desktop app.
- CPU fallback; detect hardware acceleration instead of assuming CUDA.
- Non-destructive editing and portable project files.

See [docs/ROADMAP.md](docs/ROADMAP.md).
