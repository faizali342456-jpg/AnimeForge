# AnimeForge Roadmap

## Stage 1 — Rust foundation
- [x] Rust workspace and core crate
- [x] Serializable project settings and project identity
- [x] Timeline, tracks, clips, and basic validation
- [x] Initial unit tests
- [ ] Project file versioning and migrations

## Stage 2 — Media engine
- [ ] FFmpeg integration and media probing
- [ ] Import media and generate thumbnails
- [ ] Audio waveform generation
- [ ] Preview playback

## Stage 3 — Editing workflow
- [ ] Multitrack timeline interface
- [ ] Trim, split, move, ripple operations
- [ ] Undo and redo command history
- [ ] Save and reopen projects

## Stage 4 — Anime toolkit
- [ ] Keyframed zoom, pan, rotation, and crop
- [ ] Velocity curves and time remapping
- [ ] Camera shake and motion blur
- [ ] Glow, blur, color, and compositing effects
- [ ] Manga panels, overlays, and transitions
- [ ] Captions and text presets

## Stage 5 — Local AI assistance
- [ ] Beat and scene analysis
- [ ] Speech transcription and subtitle generation
- [ ] Highlight detection and edit suggestions
- [ ] Optional local models with CPU fallback

## Stage 6 — Rendering and delivery
- [ ] FFmpeg render pipeline
- [ ] Export presets for 16:9, 9:16, and 1:1
- [ ] Hardware acceleration capability detection
- [ ] Render queue and progress reporting

## Development principles
AnimeForge is intended to remain free and local-first. GPU acceleration must be detected at runtime; AMD hardware must not be treated as CUDA-compatible by default. Every milestone should build and test before the next one begins.
