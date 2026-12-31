fn main() {
    println!("cargo:rerun-if-changed=native/windows-x64/mpv.lib");
    println!("cargo:rustc-link-search=native=native/windows-x64");
    println!("cargo:rustc-link-lib=dylib=mpv");

    // Exe-Icon und Versionsinformationen nur für Windows-Ziele einbetten.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // Beim Build/Release durch RustBuilder liefert dessen `.res`-Datei
    // VersionInfo und Icon. Eigene winresource-Ressourcen würden sonst zu
    // CVT1100 (doppelte Ressource) führen.
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    let linked_resource = std::env::var("CARGO_ENCODED_RUSTFLAGS")
        .map(|flags| {
            flags.split('\x1f').any(|part| {
                part.strip_prefix("link-arg=")
                    .is_some_and(|arg| arg.to_ascii_lowercase().ends_with(".res"))
            })
        })
        .unwrap_or(false);
    if linked_resource {
        return;
    }

    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR fehlt"),
    );
    let icon = manifest_dir.join("assets/icons/mediaplayer.ico");
    println!("cargo:rerun-if-changed={}", icon.display());

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned());
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(icon.to_str().expect("Icon-Pfad ist kein gültiges UTF-8"));
    resource.set("ProductName", "MediaPlayer");
    resource.set("FileDescription", "MediaPlayer - Audio- und Videoplayer");
    resource.set("OriginalFilename", "mediaplayer.exe");
    resource.set("ProductVersion", &format!("{version}.0"));
    resource.set("FileVersion", &format!("{version}.0"));
    resource
        .compile()
        .expect("Windows-Ressourcen konnten nicht kompiliert werden");
}
