# AnimeForge

A free, local-first desktop video editor being built for anime edits, manga-panel edits, AMVs, and short-form cinematic videos.

## Current build

The first desktop editor shell is now in the repository. It includes:
- Native dark desktop interface
- Project bin and multi-file media import
- Basic multitrack timeline with selectable clips
- Add video/audio tracks, title cards, and image placeholders
- Save and open `.aforge` project files

**Current limitations:** imported media is represented by temporary five-second timeline clips. The preview is currently a placeholder; decoding, playback, media probing, thumbnails, and export are not implemented yet.

## Build from source

Install the stable Rust toolchain and required platform build tools, then run:

```bash
cargo test
cargo run -p animeforge-desktop
```

The desktop UI uses eframe/egui. Native file dialogs use rfd.

## Design principles

- Free and local-first; no required paid subscription.
- Rust core and modular desktop app.
- CPU fallback; detect available hardware acceleration rather than assuming CUDA.
- Non-destructive editing and portable project files.

See [docs/ROADMAP.md](docs/ROADMAP.md).
