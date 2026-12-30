mod editor;
mod media;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AnimeForge")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "AnimeForge",
        options,
        Box::new(|_cc| Ok(Box::new(editor::AnimeForgeApp::default()))),
    )
}
