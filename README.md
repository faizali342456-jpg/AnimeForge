# AnimeForge

**AnimeForge** is a free, local-first video editor being built for anime edits, manga-panel edits, AMVs, and short-form cinematic videos.

The goal is to combine a proper multitrack editor with anime-focused tools: velocity and time remapping, keyframed camera moves, shakes, manga layouts, glow, blur, transitions, captions, beat-aware editing, and AI-assisted workflows.

## Project status

AnimeForge is in its foundation stage. The repository currently contains the Rust project model and timeline foundation. Playback, a graphical editor, AI features, and final rendering are not implemented yet.

## Principles

- Free and local-first; no required paid subscription.
- Rust core with a modular desktop interface.
- CPU fallback, with hardware acceleration detected rather than assumed.
- Non-destructive editing and portable project files.
- Built in stages, with working tests and clear documentation.

## Workspace

- `crates/forge-core` — project settings, timeline, clips, and validation.
- `apps/desktop` — initial desktop application entry point.

## Build

Install a current stable Rust toolchain, then run:

```bash
cargo test
cargo run -p animeforge-desktop
```

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).

## License

MIT. See [LICENSE](LICENSE).
