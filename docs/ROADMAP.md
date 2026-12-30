# AnimeForge Roadmap

## Stage 1 — Rust foundation
- [x] Rust workspace and core crate
- [x] Serializable project settings and project identity
- [x] Timeline, tracks, clips, and validation
- [x] Initial unit tests

## Stage 2 — First desktop editor shell
- [x] Native desktop window and dark editor layout
- [x] Project bin and media file import
- [x] Basic multitrack timeline display and clip selection
- [x] Add title/image placeholder clips and tracks
- [x] Save and open project files
- [ ] Real media metadata, thumbnails, and duration probing
- [ ] Preview playback and audio monitoring

## Stage 3 — Editing workflow
- [ ] Drag clips, trim edges, split, ripple delete, snapping
- [ ] Undo and redo command history
- [ ] Clip properties and keyframe editor
- [ ] Save/reopen project migration support

## Stage 4 — Anime toolkit
- [ ] Keyframed zoom, pan, rotation, and crop
- [ ] Velocity curves and time remapping
- [ ] Camera shake and motion blur
- [ ] Glow, blur, color, and compositing effects
- [ ] Manga panels, overlays, transitions, and text presets

## Stage 5 — Media and AI
- [ ] FFmpeg integration, probing, thumbnails, waveform
- [ ] Preview playback and render pipeline
- [ ] Beat and scene analysis
- [ ] Speech transcription and subtitle generation
- [ ] Local AI highlights and edit suggestions

## Stage 6 — Delivery
- [ ] Export presets for 16:9, 9:16, and 1:1
- [ ] Hardware acceleration capability detection
- [ ] Render queue and progress reporting

AnimeForge is intended to remain free and local-first. GPU acceleration must be detected at runtime; AMD hardware must not be treated as CUDA-compatible by default.
