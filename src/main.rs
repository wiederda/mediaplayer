#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod cd;
mod icons;
mod platform;
mod ripper;
mod theme;

fn main() -> eframe::Result<()> {
    let (window_size, window_position) = app::load_window_geometry();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("MediaPlayer")
        .with_inner_size(window_size)
        .with_min_inner_size([760.0, 480.0]);
    if let Some(position) = window_position {
        viewport = viewport.with_position(position);
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "MediaPlayer",
        options,
        Box::new(|cc| Ok(Box::new(app::MediaPlayerApp::new(cc)))),
    )
}
