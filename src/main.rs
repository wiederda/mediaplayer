#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod cd;
mod icons;
mod platform;
mod ripper;
mod shell;
mod theme;
#[cfg(windows)]
mod instance;

fn main() -> eframe::Result<()> {
    // Dateien aus der Kommandozeile ("Öffnen mit", Standardplayer, Verknüpfungen)
    // werden direkt in die Playlist übernommen und wiedergegeben.
    let raw_args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if raw_args.iter().any(|arg| arg == "-h" || arg == "--help") {
        show_cli_text(&format!(
            "MediaPlayer {}\n\nVerwendung:\n  mediaplayer [OPTIONEN] [DATEI ...]\n\nOptionen:\n  -h, --help       Diese Hilfe anzeigen\n  -v, --version    Programmversion anzeigen\n\nOhne Option werden übergebene Mediendateien geöffnet.",
            env!("CARGO_PKG_VERSION")
        ));
        return Ok(());
    }
    if raw_args.iter().any(|arg| arg == "-v" || arg == "--version") {
        show_cli_text(&format!("MediaPlayer {}", env!("CARGO_PKG_VERSION")));
        return Ok(());
    }
    let args = raw_args.into_iter().map(std::path::PathBuf::from).collect::<Vec<_>>();
    #[cfg(windows)]
    let (initial_files, incoming_files) = match instance::start(args) {
        instance::Start::Primary { initial_files, incoming_files } => (initial_files, Some(incoming_files)),
        instance::Start::Forwarded => return Ok(()),
    };
    #[cfg(not(windows))]
    let (initial_files, incoming_files): (Vec<_>, Option<std::sync::mpsc::Receiver<Vec<std::path::PathBuf>>>) =
        (args.into_iter().filter(|path| path.is_file()).collect(), None);

    let (window_size, window_position) = app::load_window_geometry();
    let window_icon = eframe::icon_data::from_png_bytes(include_bytes!(
        "../assets/icons/mediaplayer.png"
    ))
    .expect("Fenster-Icon konnte nicht geladen werden");
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("MediaPlayer")
        .with_icon(window_icon)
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
        Box::new(move |cc| Ok(Box::new(app::MediaPlayerApp::new(cc, initial_files, incoming_files)))),
    )
}

#[cfg(windows)]
fn show_cli_text(text: &str) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
        fn GetStdHandle(kind: u32) -> *mut core::ffi::c_void;
        fn GetConsoleMode(handle: *mut core::ffi::c_void, mode: *mut u32) -> i32;
        fn WriteConsoleW(handle: *mut core::ffi::c_void, buffer: *const u16, count: u32, written: *mut u32, reserved: *mut core::ffi::c_void) -> i32;
        fn WriteFile(handle: *mut core::ffi::c_void, buffer: *const core::ffi::c_void, count: u32, written: *mut u32, overlapped: *mut core::ffi::c_void) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = (-11_i32) as u32;

    unsafe { AttachConsole(ATTACH_PARENT_PROCESS); }
    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if handle.is_null() || handle as isize == -1 { return; }
    let output = format!("{text}\r\n");
    let mut mode = 0;
    if unsafe { GetConsoleMode(handle, &mut mode) } != 0 {
        let wide_output = output.encode_utf16().collect::<Vec<_>>();
        let mut written = 0;
        unsafe { WriteConsoleW(handle, wide_output.as_ptr(), wide_output.len() as u32, &mut written, std::ptr::null_mut()); }
    } else {
        let bytes = output.as_bytes();
        let mut written = 0;
        unsafe { WriteFile(handle, bytes.as_ptr().cast(), bytes.len() as u32, &mut written, std::ptr::null_mut()); }
    }
}

#[cfg(not(windows))]
fn show_cli_text(text: &str) {
    println!("{text}");
}
