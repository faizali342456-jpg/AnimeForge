use eframe::egui;
use std::collections::HashMap;
use forge_core::{AnimeForgeProject, Clip, ClipKind, Track, TrackKind};
use std::path::PathBuf;
use uuid::Uuid;
use crate::media::{self, MediaInfo};

const PANEL: egui::Color32 = egui::Color32::from_rgb(23, 24, 31);
const PANEL_ALT: egui::Color32 = egui::Color32::from_rgb(30, 31, 40);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(151, 105, 255);
const MUTED: egui::Color32 = egui::Color32::from_rgb(145, 148, 164);

pub struct AnimeForgeApp {
    project: AnimeForgeProject,
    project_path: Option<PathBuf>,
    selected_track: usize,
    selected_clip: Option<Uuid>,
    playhead_us: u64,
    zoom: f32,
    status: String,
    dirty: bool,
    media_info: HashMap<String, MediaInfo>,
    preview_texture: Option<(String, egui::TextureHandle)>,
}

impl Default for AnimeForgeApp {
    fn default() -> Self {
        let mut project = AnimeForgeProject::new("Untitled Anime Edit");
        project.timeline.add_track(Track::new("V1  •  MAIN VIDEO", TrackKind::Video));
        project.timeline.add_track(Track::new("V2  •  OVERLAYS", TrackKind::Overlay));
        project.timeline.add_track(Track::new("A1  •  MUSIC", TrackKind::Audio));
        project.timeline.add_track(Track::new("T1  •  CAPTIONS", TrackKind::Captions));
        Self {
            project,
            project_path: None,
            selected_track: 0,
            selected_clip: None,
            playhead_us: 0,
            zoom: 1.0,
            status: "Welcome to AnimeForge. Import footage to begin.".into(),
            dirty: false,
            media_info: HashMap::new(),
            preview_texture: None,
        }
    }
}

impl AnimeForgeApp {
    fn save_project(&mut self) {
        let path = self.project_path.clone().or_else(|| {
            rfd::FileDialog::new()
                .add_filter("AnimeForge Project", &["aforge", "json"])
                .set_file_name("my-anime-edit.aforge")
                .save_file()
        });
        if let Some(path) = path {
            match self.project.to_json_pretty() {
                Ok(data) => match std::fs::write(&path, data) {
                    Ok(()) => {
                        self.project_path = Some(path);
                        self.dirty = false;
                        self.status = "Project saved successfully.".into();
                    }
                    Err(error) => self.status = format!("Save failed: {error}"),
                },
                Err(error) => self.status = format!("Could not serialize project: {error}"),
            }
        }
    }

    fn open_project(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("AnimeForge Project", &["aforge", "json"])
            .pick_file()
        {
            match std::fs::read_to_string(&path) {
                Ok(data) => match AnimeForgeProject::from_json(&data) {
                    Ok(project) => {
                        self.project = project;
                        self.project_path = Some(path);
                        self.selected_clip = None;
                        self.selected_track = 0;
                        self.playhead_us = 0;
                        self.dirty = false;
                        self.status = "Project opened.".into();
                    }
                    Err(error) => self.status = format!("Invalid project file: {error}"),
                },
                Err(error) => self.status = format!("Could not read file: {error}"),
            }
        }
    }

    fn import_media(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Media", &["mp4", "mov", "mkv", "webm", "avi", "mp3", "wav", "flac", "png", "jpg", "jpeg", "webp"])
            .pick_files()
        {
            let mut imported = 0usize;
            for path in paths {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("Imported media").to_owned();
                let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let kind = match extension.as_str() {
                    "mp3" | "wav" | "flac" | "aac" | "ogg" => ClipKind::Audio,
                    "png" | "jpg" | "jpeg" | "webp" => ClipKind::Image,
                    _ => ClipKind::Video,
                };
                let track_kind = if kind == ClipKind::Audio { TrackKind::Audio } else { TrackKind::Video };
                let track_index = self.project.timeline.tracks.iter().position(|t| t.kind == track_kind)
                    .unwrap_or_else(|| {
                        self.project.timeline.add_track(Track::new(
                            if track_kind == TrackKind::Audio { "A • IMPORTED AUDIO" } else { "V • IMPORTED MEDIA" },
                            track_kind,
                        ));
                        self.project.timeline.tracks.len() - 1
                    });
                let path_string = path.to_string_lossy().into_owned();
                let probed = media::probe(&path).ok();
                let duration = probed.as_ref().map(|m| m.duration_us).filter(|d| *d > 0).unwrap_or(5_000_000);
                let mut info = probed.unwrap_or_default();
                if kind == ClipKind::Video || kind == ClipKind::Image {
                    let cache = std::env::temp_dir().join("AnimeForge").join("thumbnails");
                    info.thumbnail = media::make_thumbnail(&path, &cache).ok();
                }
                self.media_info.insert(path_string.clone(), info);
                let clip = Clip {
                    source: Some(path_string),
                    ..Clip::new(name, kind, self.playhead_us, duration)
                };
                if self.project.timeline.tracks[track_index].add_clip(clip).is_ok() {
                    self.selected_track = track_index;
                    imported += 1;
                }
            }
            if imported > 0 {
                self.dirty = true;
                self.status = if media::ffmpeg_available() {
                    format!("Imported {imported} file(s). Media duration and stream details were probed; thumbnails cached when supported.")
                } else {
                    format!("Imported {imported} file(s). Install FFmpeg and add ffmpeg + ffprobe to PATH for real durations and thumbnails.")
                };
            }
        }
    }

    fn add_clip(&mut self, kind: ClipKind, track_kind: TrackKind, label: &str) {
        let index = self.project.timeline.tracks.iter().position(|t| t.kind == track_kind)
            .unwrap_or_else(|| {
                self.project.timeline.add_track(Track::new(label, track_kind));
                self.project.timeline.tracks.len() - 1
            });
        let clip = Clip::new(label, kind, self.playhead_us, 3_000_000);
        self.selected_clip = Some(clip.id);
        let _ = self.project.timeline.tracks[index].add_clip(clip);
        self.selected_track = index;
        self.dirty = true;
    }

    fn delete_selected(&mut self) {
        if let Some(id) = self.selected_clip {
            for track in &mut self.project.timeline.tracks {
                track.clips.retain(|clip| clip.id != id);
            }
            self.selected_clip = None;
            self.dirty = true;
            self.status = "Selected clip deleted.".into();
        }
    }

    fn selected_clip_info(&self) -> Option<(String, u64, u64, Option<String>)> {
        let id = self.selected_clip?;
        self.project.timeline.tracks.iter().flat_map(|t| t.clips.iter())
            .find(|c| c.id == id)
            .map(|c| (c.name.clone(), c.start_us, c.duration_us, c.source.clone()))
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new("ANIME").color(ACCENT).strong());
            ui.heading(egui::RichText::new("FORGE").color(egui::Color32::WHITE).strong());
            ui.separator();
            if ui.button("＋ Import").clicked() { self.import_media(); }
            if ui.button("＋ Text").clicked() { self.add_clip(ClipKind::Text, TrackKind::Captions, "TEXT • New title"); }
            if ui.button("＋ Video Track").clicked() {
                let n = self.project.timeline.tracks.iter().filter(|t| t.kind == TrackKind::Video).count() + 1;
                self.project.timeline.add_track(Track::new(format!("V{n}  •  VIDEO"), TrackKind::Video));
                self.dirty = true;
            }
            if ui.button("＋ Audio Track").clicked() {
                let n = self.project.timeline.tracks.iter().filter(|t| t.kind == TrackKind::Audio).count() + 1;
                self.project.timeline.add_track(Track::new(format!("A{n}  •  AUDIO"), TrackKind::Audio));
                self.dirty = true;
            }
            ui.separator();
            if ui.button("Open").clicked() { self.open_project(); }
            if ui.button("Save").clicked() { self.save_project(); }
            if ui.button("Save As").clicked() {
                self.project_path = None;
                self.save_project();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(if self.dirty { "● UNSAVED" } else { "● READY" })
                    .color(if self.dirty { egui::Color32::YELLOW } else { egui::Color32::from_rgb(105, 210, 160) }));
            });
        });
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("PREVIEW MONITOR").strong().color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} × {}  •  {} FPS", self.project.settings.width, self.project.settings.height, self.project.settings.fps_num));
                });
            });
            let available = ui.available_size();
            let height = (available.y - 4.0).max(190.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(available.x, height), egui::Sense::hover());
            ui.painter().rect_filled(rect, 8.0, egui::Color32::from_rgb(10, 11, 16));

            let selected_source = self.selected_clip_info().and_then(|(_, _, _, source)| source);
            if let Some(source) = selected_source {
                if let Some(info) = self.media_info.get(&source) {
                    if let Some(path) = &info.thumbnail {
                        let key = path.to_string_lossy().into_owned();
                        if self.preview_texture.as_ref().map(|(k, _)| k != &key).unwrap_or(true) {
                            if let Ok(bytes) = std::fs::read(path) {
                                if let Ok(decoded) = image::load_from_memory(&bytes) {
                                    let rgba = decoded.to_rgba8();
                                    let size = [rgba.width() as usize, rgba.height() as usize];
                                    let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                                    self.preview_texture = Some((key.clone(), ui.ctx().load_texture(key, color, egui::TextureOptions::LINEAR)));
                                }
                            }
                        }
                        if let Some((_, texture)) = &self.preview_texture {
                            let image = egui::Image::new(texture).fit_to_exact_size(rect.size());
                            ui.put(rect, image);
                        }
                    } else {
                        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER,
                            "No video thumbnail available", egui::FontId::proportional(15.0), MUTED);
                    }
                    let resolution = match (info.width, info.height) {
                        (Some(w), Some(h)) => format!("{w}×{h}"),
                        _ => "Audio / unknown dimensions".into(),
                    };
                    ui.painter().text(rect.left_bottom() + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM,
                        format!("{}  •  {}", resolution, info.duration_us as f64 / 1_000_000.0),
                        egui::FontId::proportional(11.0), egui::Color32::WHITE);
                }
            } else {
                let center = rect.center();
                ui.painter().text(center - egui::vec2(0.0, 22.0), egui::Align2::CENTER_CENTER,
                    "ANIMEFORGE", egui::FontId::proportional(30.0), ACCENT);
                ui.painter().text(center + egui::vec2(0.0, 18.0), egui::Align2::CENTER_CENTER,
                    "SELECT A MEDIA CLIP TO VIEW ITS THUMBNAIL", egui::FontId::proportional(12.0), MUTED);
            }
        });
    }

    fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("TIMELINE").strong().color(MUTED));
            ui.separator();
            if ui.button("−").clicked() { self.zoom = (self.zoom / 1.2).max(0.35); }
            ui.label(format!("{:.1}×", self.zoom));
            if ui.button("＋").clicked() { self.zoom = (self.zoom * 1.2).min(5.0); }
            if ui.button("Delete selected").clicked() { self.delete_selected(); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("PLAYHEAD  {:02}:{:02}.{:03}",
                    self.playhead_us / 60_000_000,
                    (self.playhead_us / 1_000_000) % 60,
                    (self.playhead_us / 1_000) % 1_000));
            });
        });
        ui.separator();
        let label_width = 148.0;
        let px_per_second = 90.0 * self.zoom;
        egui::ScrollArea::both().auto_shrink([false, false]).max_height(270.0).show(ui, |ui| {
            let total_seconds = self.project.timeline.tracks.iter().flat_map(|t| t.clips.iter())
                .map(|c| c.end_us()).max().unwrap_or(30_000_000).max(30_000_000) as f32 / 1_000_000.0;
            let timeline_width = (total_seconds * px_per_second).max(900.0);
            ui.horizontal(|ui| {
                ui.allocate_exact_size(egui::vec2(label_width, 24.0), egui::Sense::hover());
                let (r, response) = ui.allocate_exact_size(egui::vec2(timeline_width, 24.0), egui::Sense::click());
                ui.painter().rect_filled(r, 0.0, PANEL_ALT);
                let step = if self.zoom > 2.0 { 1 } else { 5 };
                for second in (0..=(total_seconds.ceil() as usize)).step_by(step) {
                    let x = r.left() + second as f32 * px_per_second;
                    ui.painter().line_segment([egui::pos2(x, r.top()), egui::pos2(x, r.bottom())], egui::Stroke::new(1.0, egui::Color32::from_gray(65)));
                    ui.painter().text(egui::pos2(x + 4.0, r.center().y), egui::Align2::LEFT_CENTER,
                        format!("{:02}:{:02}", second / 60, second % 60), egui::FontId::proportional(10.0), MUTED);
                }
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.playhead_us = (((pos.x - r.left()).max(0.0) / px_per_second) * 1_000_000.0) as u64;
                    }
                }
            });

            let mut selected = self.selected_clip;
            for (index, track) in self.project.timeline.tracks.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (label_rect, _) = ui.allocate_exact_size(egui::vec2(label_width, 48.0), egui::Sense::hover());
                    ui.painter().rect_filled(label_rect, 3.0, PANEL_ALT);
                    ui.painter().text(label_rect.left_center() + egui::vec2(9.0, 0.0), egui::Align2::LEFT_CENTER,
                        &track.name, egui::FontId::proportional(11.0), if index == self.selected_track { ACCENT } else { egui::Color32::LIGHT_GRAY });
                    let (lane, _) = ui.allocate_exact_size(egui::vec2(timeline_width, 48.0), egui::Sense::hover());
                    ui.painter().rect_filled(lane, 2.0, PANEL);
                    for clip in &track.clips {
                        let x = lane.left() + clip.start_us as f32 / 1_000_000.0 * px_per_second;
                        let w = (clip.duration_us as f32 / 1_000_000.0 * px_per_second).max(34.0);
                        let clip_rect = egui::Rect::from_min_size(egui::pos2(x, lane.top() + 5.0), egui::vec2(w, 38.0));
                        let color = match clip.kind {
                            ClipKind::Video => egui::Color32::from_rgb(67, 91, 153),
                            ClipKind::Audio => egui::Color32::from_rgb(42, 133, 105),
                            ClipKind::Text => egui::Color32::from_rgb(132, 82, 157),
                            ClipKind::Image => egui::Color32::from_rgb(157, 107, 57),
                        };
                        let fill = if selected == Some(clip.id) { ACCENT } else { color };
                        ui.painter().rect_filled(clip_rect, 4.0, fill);
                        ui.painter().text(clip_rect.left_center() + egui::vec2(7.0, 0.0), egui::Align2::LEFT_CENTER,
                            &clip.name, egui::FontId::proportional(10.0), egui::Color32::WHITE);
                        let response = ui.interact(clip_rect, ui.id().with(clip.id), egui::Sense::click());
                        if response.clicked() { selected = Some(clip.id); }
                    }
                });
            }
            self.selected_clip = selected;
        });
    }
}

impl eframe::App for AnimeForgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut style = (*ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.widgets.inactive.bg_fill = PANEL_ALT;
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 48, 76);
        style.visuals.selection.bg_fill = ACCENT;
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        ctx.set_style(style);

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            egui::Frame::NONE.fill(PANEL).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| self.top_bar(ui));
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("ANIMEFORGE  /  ").color(ACCENT).strong());
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(path) = &self.project_path {
                        ui.label(path.file_name().and_then(|n| n.to_str()).unwrap_or("Project"));
                    } else { ui.label("Unsaved project"); }
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(210.0);
                    ui.label(egui::RichText::new("PROJECT BIN").strong().color(MUTED));
                    ui.separator();
                    ui.label(egui::RichText::new(&self.project.name).strong());
                    ui.label(format!("{} tracks", self.project.timeline.tracks.len()));
                    ui.add_space(8.0);
                    if ui.button("＋ Import media").clicked() { self.import_media(); }
                    ui.separator();
                    ui.label(egui::RichText::new("MEDIA").color(MUTED).small());
                    let media: Vec<String> = self.project.timeline.tracks.iter()
                        .flat_map(|t| t.clips.iter())
                        .filter(|c| c.source.is_some())
                        .map(|c| c.name.clone()).collect();
                    if media.is_empty() {
                        ui.label(egui::RichText::new("Your imported files
will appear here.").color(MUTED).small());
                    } else {
                        for name in media { ui.label(egui::RichText::new(format!("▸ {name}")).small()); }
                    }
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("TOOLS").color(MUTED).small());
                    if ui.button("＋ Title card").clicked() { self.add_clip(ClipKind::Text, TrackKind::Captions, "TITLE • New title"); }
                    if ui.button("＋ Image layer").clicked() { self.add_clip(ClipKind::Image, TrackKind::Overlay, "IMAGE • Placeholder"); }
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("EDIT SETTINGS").color(MUTED).small());
                    ui.label("1920 × 1080");
                    ui.label("30 FPS");
                    ui.label("48 kHz audio");
                });
                ui.separator();
                ui.vertical(|ui| {
                    self.preview_panel(ui);
                });
            });
            ui.add_space(8.0);
            egui::Frame::NONE.fill(PANEL).inner_margin(egui::Margin::same(10)).corner_radius(6.0).show(ui, |ui| {
                self.timeline_panel(ui);
            });
            if let Some((name, start, duration, source)) = self.selected_clip_info() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("SELECTED").color(ACCENT).strong());
                    ui.label(name);
                    ui.label(format!("Start: {:.2}s", start as f64 / 1_000_000.0));
                    ui.label(format!("Duration: {:.2}s", duration as f64 / 1_000_000.0));
                    if source.is_some() { ui.label(egui::RichText::new("Media linked").color(egui::Color32::LIGHT_GREEN)); }
                });
            }
        });
    }
}
