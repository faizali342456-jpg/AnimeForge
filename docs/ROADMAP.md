# AnimeForge Roadmap

## Stage 1 — Rust foundation
- [x] Rust workspace and core project/timeline model
- [x] Project serialization and timeline validation tests

## Stage 2 — Desktop editor shell
- [x] Native dark UI, project bin, media import
- [x] Multitrack timeline and clip selection
- [x] Project save/open

## Stage 3 — Media ingest
- [x] FFprobe duration and stream metadata
- [x] Video dimensions and audio/video stream detection
- [x] FFmpeg thumbnail extraction and local cache
- [x] Selected media thumbnail preview
- [ ] Asynchronous probing and thumbnail generation
- [ ] Robust image-sequence and variable-frame-rate handling

## Stage 4 — Playback and editing
- [ ] Real-time video/audio playback and seeking
- [ ] Drag, trim, split, snapping, ripple delete
- [ ] Undo/redo and clip property inspector
- [ ] Waveform and thumbnail strips

## Stage 5 — Anime effects
- [ ] Keyframed zoom, pan, rotation, crop
- [ ] Velocity curves and time remapping
- [ ] Camera shake, motion blur, glow and color effects
- [ ] Manga panels, overlays, transitions, text presets

## Stage 6 — Rendering and AI
- [ ] Multitrack FFmpeg render graph and export queue
- [ ] Export presets: 16:9, 9:16, and 1:1
- [ ] Beat/scene analysis and subtitle generation
- [ ] Optional local AI edit suggestions

AnimeForge is intended to remain free and local-first. Hardware acceleration should be capability-detected; AMD hardware must not be treated as CUDA-compatible by default.
