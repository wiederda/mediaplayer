//! MediaPlayer-Konfiguration der gemeinsamen Explorer-Integration.

use rust_core_explorer::{self as file_associations, AssociationConfig};
pub use rust_core_explorer::{AssociationBackup, open_default_apps_settings};

use crate::app::MEDIA_EXTENSIONS;

const CONFIG: AssociationConfig<'static> = AssociationConfig {
    app_name: "MediaPlayer",
    prog_id: "MediaPlayer.Media",
    description: "Mediendatei",
    extensions: MEDIA_EXTENSIONS,
    // Windows soll ISO-Dateien weiterhin als Datenträgerabbilder behandeln können.
    default_exclusions: &["iso"],
};

pub fn sync(
    open_with: bool,
    default_player: bool,
    backup: &mut AssociationBackup,
) -> Result<(), String> {
    file_associations::sync(&CONFIG, open_with, default_player, backup)
}

pub fn conflicting_user_choices() -> Vec<String> {
    file_associations::conflicting_user_choices(&CONFIG)
}
