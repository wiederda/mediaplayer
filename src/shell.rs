//! Explorer-Integration unter Windows: Eintrag „Öffnen mit“ und Standardplayer.
//!
//! Alle Einträge werden ausschließlich für den aktuellen Benutzer unter
//! `HKEY_CURRENT_USER\Software\Classes` geschrieben. Dadurch sind keine
//! Administratorrechte nötig und systemweite Einstellungen bleiben unberührt.
//!
//! Beim Setzen des Standardplayers werden die vorherigen Zuordnungen je
//! Dateiendung gesichert, damit das Abschalten den ursprünglichen Zustand
//! wiederherstellen kann.

use std::collections::BTreeMap;

use crate::app::MEDIA_EXTENSIONS;

/// Sicherung der bisherigen Standardzuordnung je Dateiendung.
/// `None` bedeutet: Es gab keinen benutzereigenen Eintrag, der wiederhergestellt werden müsste.
pub type AssociationBackup = BTreeMap<String, Option<String>>;

/// ProgId, unter der der MediaPlayer im Explorer registriert wird.
const PROG_ID: &str = "MediaPlayer.Media";

/// Endungen, für die der MediaPlayer als Standardplayer eingetragen wird.
/// ISO-Dateien bleiben ausgenommen, weil Windows sie zum Bereitstellen von Images verwendet.
fn default_extensions() -> impl Iterator<Item = &'static str> {
    MEDIA_EXTENSIONS.iter().copied().filter(|extension| *extension != "iso")
}

#[cfg(not(windows))]
pub fn sync(_open_with: bool, _default_player: bool, _backup: &mut AssociationBackup) -> Result<(), String> {
    Ok(())
}

#[cfg(not(windows))]
pub fn open_default_apps_settings() -> Result<(), String> {
    Err("Die Auswahl der Standard-Apps gibt es nur unter Windows.".into())
}

#[cfg(not(windows))]
pub fn conflicting_user_choices() -> Vec<&'static str> {
    Vec::new()
}

#[cfg(windows)]
pub fn sync(open_with: bool, default_player: bool, backup: &mut AssociationBackup) -> Result<(), String> {
    use win::{delete_tree, delete_value, notify_shell, read_string, write_string};

    let exe = std::env::current_exe()
        .map_err(|error| format!("Der Programmpfad konnte nicht ermittelt werden: {error}"))?;
    let file_name = exe.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| "Der Programmname konnte nicht ermittelt werden.".to_string())?;
    let exe = exe.to_string_lossy().into_owned();
    let icon = format!("\"{exe}\",0");
    let command = format!("\"{exe}\" \"%1\"");

    if open_with || default_player {
        write_string(&format!("Software\\Classes\\{PROG_ID}"), None, "Mediendatei")?;
        write_string(&format!("Software\\Classes\\{PROG_ID}"), Some("FriendlyTypeName"), "Mediendatei")?;
        write_string(&format!("Software\\Classes\\{PROG_ID}\\DefaultIcon"), None, &icon)?;
        write_string(&format!("Software\\Classes\\{PROG_ID}\\shell\\open\\command"), None, &command)?;
        write_string(&format!("Software\\Classes\\{PROG_ID}\\Application"), None, "MediaPlayer")?;
        write_string(&format!("Software\\Classes\\{PROG_ID}\\Application"), Some("ApplicationName"), "MediaPlayer")?;
        write_string(&format!("Software\\Classes\\{PROG_ID}\\Application"), Some("ApplicationIcon"), &icon)?;
    }

    let app_key = format!("Software\\Classes\\Applications\\{file_name}");
    if open_with {
        write_string(&app_key, Some("FriendlyAppName"), "MediaPlayer")?;
        write_string(&format!("{app_key}\\DefaultIcon"), None, &icon)?;
        write_string(&format!("{app_key}\\shell\\open\\command"), None, &command)?;
        for extension in MEDIA_EXTENSIONS {
            write_string(&format!("{app_key}\\SupportedTypes\\.{extension}"), None, "")?;
            write_string(&format!("Software\\Classes\\.{extension}\\OpenWithProgids"), Some(PROG_ID), "")?;
        }
    } else {
        delete_tree(&app_key)?;
    }

    if default_player {
        for extension in default_extensions() {
            let key = format!("Software\\Classes\\.{extension}");
            let current = read_string(&key, None)?;
            backup.entry(extension.to_string())
                .or_insert_with(|| current.filter(|value| !value.eq_ignore_ascii_case(PROG_ID)));
            write_string(&key, None, PROG_ID)?;
            write_string(&format!("{key}\\OpenWithProgids"), Some(PROG_ID), "")?;
        }
    } else {
        // Nur Einträge zurücknehmen, die noch auf den MediaPlayer zeigen.
        for (extension, previous) in std::mem::take(backup) {
            let key = format!("Software\\Classes\\.{extension}");
            if read_string(&key, None)?.as_deref().is_some_and(|value| value.eq_ignore_ascii_case(PROG_ID)) {
                match previous {
                    Some(value) => write_string(&key, None, &value)?,
                    None => delete_value(&key, None)?,
                }
            }
        }
    }

    if !open_with && !default_player {
        delete_tree(&format!("Software\\Classes\\{PROG_ID}"))?;
        for extension in MEDIA_EXTENSIONS {
            delete_value(&format!("Software\\Classes\\.{extension}\\OpenWithProgids"), Some(PROG_ID))?;
        }
    }

    notify_shell();
    Ok(())
}

/// Dateiendungen, für die Windows bereits eine andere Standard-App des Benutzers kennt.
///
/// Windows 10/11 speichert die Auswahl des Benutzers in `UserChoice` und ignoriert
/// programmatische Änderungen daran. Diese Endungen müssen in den Windows-Einstellungen
/// bestätigt werden.
#[cfg(windows)]
pub fn conflicting_user_choices() -> Vec<&'static str> {
    default_extensions()
        .filter(|extension| {
            let path = format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\.{extension}\\UserChoice");
            win::read_string(&path, Some("ProgId")).ok().flatten()
                .is_some_and(|prog_id| !prog_id.eq_ignore_ascii_case(PROG_ID))
        })
        .collect()
}

#[cfg(windows)]
pub fn open_default_apps_settings() -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg("ms-settings:defaultapps")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Die Windows-Einstellungen konnten nicht geöffnet werden: {error}"))
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    type Hkey = *mut c_void;

    const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as Hkey;
    const KEY_READ: u32 = 0x2_0019;
    const KEY_WRITE: u32 = 0x2_0006;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: i32 = 0;
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;

    struct Key(Hkey);

    impl Drop for Key {
        fn drop(&mut self) {
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn name_ptr(name: &Option<Vec<u16>>) -> *const u16 {
        name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr())
    }

    fn open(path: &str, access: u32) -> Option<Key> {
        let path = wide(path);
        let mut key: Hkey = std::ptr::null_mut();
        let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, access, &mut key) };
        (status == ERROR_SUCCESS).then_some(Key(key))
    }

    fn create(path: &str) -> Result<Key, String> {
        let path = wide(path);
        let mut key: Hkey = std::ptr::null_mut();
        let mut disposition = 0_u32;
        let status = unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, std::ptr::null(), 0,
                KEY_READ | KEY_WRITE, std::ptr::null(), &mut key, &mut disposition)
        };
        if status != ERROR_SUCCESS {
            return Err(format!("Der Registrierungseintrag konnte nicht geöffnet werden (Fehler {status})."));
        }
        Ok(Key(key))
    }

    pub fn write_string(path: &str, name: Option<&str>, value: &str) -> Result<(), String> {
        let key = create(path)?;
        let name = name.map(wide);
        let data = wide(value);
        let status = unsafe {
            RegSetValueExW(key.0, name_ptr(&name), 0, REG_SZ,
                data.as_ptr() as *const u8, (data.len() * std::mem::size_of::<u16>()) as u32)
        };
        if status != ERROR_SUCCESS {
            return Err(format!("Der Registrierungswert konnte nicht geschrieben werden (Fehler {status})."));
        }
        Ok(())
    }

    pub fn read_string(path: &str, name: Option<&str>) -> Result<Option<String>, String> {
        let Some(key) = open(path, KEY_READ) else { return Ok(None); };
        let name = name.map(wide);
        let mut kind = 0_u32;
        let mut size = 0_u32;
        let status = unsafe {
            RegQueryValueExW(key.0, name_ptr(&name), std::ptr::null_mut(), &mut kind,
                std::ptr::null_mut(), &mut size)
        };
        if status != ERROR_SUCCESS || size == 0 {
            return Ok(None);
        }
        let mut data = vec![0_u8; size as usize];
        let status = unsafe {
            RegQueryValueExW(key.0, name_ptr(&name), std::ptr::null_mut(), &mut kind,
                data.as_mut_ptr(), &mut size)
        };
        if status != ERROR_SUCCESS {
            return Ok(None);
        }
        let text = data.as_chunks::<2>().0.iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .take_while(|unit| *unit != 0)
            .collect::<Vec<u16>>();
        Ok(Some(String::from_utf16_lossy(&text)))
    }

    pub fn delete_value(path: &str, name: Option<&str>) -> Result<(), String> {
        let Some(key) = open(path, KEY_READ | KEY_WRITE) else { return Ok(()); };
        let name = name.map(wide);
        let status = unsafe { RegDeleteValueW(key.0, name_ptr(&name)) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(format!("Der Registrierungswert konnte nicht entfernt werden (Fehler {status})."));
        }
        Ok(())
    }

    pub fn delete_tree(path: &str) -> Result<(), String> {
        let path = wide(path);
        let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path.as_ptr()) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(format!("Der Registrierungseintrag konnte nicht entfernt werden (Fehler {status})."));
        }
        Ok(())
    }

    pub fn notify_shell() {
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, 0, std::ptr::null(), std::ptr::null()) };
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegCreateKeyExW(key: Hkey, sub_key: *const u16, reserved: u32, class: *const u16,
            options: u32, access: u32, security: *const c_void, result: *mut Hkey,
            disposition: *mut u32) -> i32;
        fn RegOpenKeyExW(key: Hkey, sub_key: *const u16, options: u32, access: u32,
            result: *mut Hkey) -> i32;
        fn RegSetValueExW(key: Hkey, name: *const u16, reserved: u32, kind: u32,
            data: *const u8, len: u32) -> i32;
        fn RegQueryValueExW(key: Hkey, name: *const u16, reserved: *mut u32, kind: *mut u32,
            data: *mut u8, len: *mut u32) -> i32;
        fn RegDeleteValueW(key: Hkey, name: *const u16) -> i32;
        fn RegDeleteTreeW(key: Hkey, sub_key: *const u16) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    struct Restore;

    impl Drop for Restore {
        fn drop(&mut self) {
            let mut backup = AssociationBackup::new();
            let _ = sync(false, false, &mut backup);
        }
    }

    #[test]
    fn register_and_remove_integration() {
        let _restore = Restore;
        let original_mp3 = win::read_string("Software\\Classes\\.mp3", None).unwrap();
        let file_name = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        let mut backup = AssociationBackup::new();

        sync(true, false, &mut backup).unwrap();
        assert_eq!(
            win::read_string(&format!("Software\\Classes\\Applications\\{file_name}"), Some("FriendlyAppName")).unwrap().as_deref(),
            Some("MediaPlayer")
        );
        assert!(win::read_string("Software\\Classes\\.mp3\\OpenWithProgids", Some(PROG_ID)).unwrap().is_some());
        assert_eq!(
            win::read_string(&format!("Software\\Classes\\{PROG_ID}"), None).unwrap().as_deref(),
            Some("Mediendatei")
        );
        assert!(win::read_string(&format!("Software\\Classes\\{PROG_ID}\\shell\\open\\command"), None).unwrap()
            .is_some_and(|command| command.contains("%1")));
        assert_eq!(win::read_string("Software\\Classes\\.mp3", None).unwrap(), original_mp3, "„Öffnen mit“ darf die Standardzuordnung nicht ändern");
        assert!(backup.is_empty(), "Ohne Standardplayer darf nichts gesichert werden");

        sync(true, true, &mut backup).unwrap();
        assert_eq!(win::read_string("Software\\Classes\\.mp3", None).unwrap().as_deref(), Some(PROG_ID));
        assert_eq!(backup.get("mp3"), Some(&original_mp3));
        assert!(backup.get("iso").is_none(), "ISO-Dateien werden nicht als Standard gesetzt");

        sync(false, false, &mut backup).unwrap();
        assert!(backup.is_empty());
        assert_eq!(win::read_string(&format!("Software\\Classes\\Applications\\{file_name}"), Some("FriendlyAppName")).unwrap(), None);
        assert_eq!(win::read_string("Software\\Classes\\.mp3", None).unwrap(), original_mp3);
        assert_eq!(win::read_string("Software\\Classes\\.mp3\\OpenWithProgids", Some(PROG_ID)).unwrap(), None);
        assert_eq!(win::read_string(&format!("Software\\Classes\\{PROG_ID}"), None).unwrap(), None);
    }
}
