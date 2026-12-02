//! Starting Glint when the user signs in, backed by RUNE's cross-platform `login_item` API
//! (`HKCU\...\Run` on Windows, XDG autostart / Flatpak Background portal on Linux,
//! `SMAppService` on macOS). Passes [`BACKGROUND`] so a login start can wait in the tray.

use rune::login_item::{LoginItemOptions, set_enabled_with};

/// The argument a start at login carries.
pub const BACKGROUND: &str = "--background";

/// Whether this run was started at login (and so may stay in the tray).
pub fn started_at_login() -> bool {
    std::env::args().any(|a| a == BACKGROUND)
}

/// Turns launch at login on or off on a background task so the UI thread never waits on OS
/// registry or filesystem calls.
pub fn apply(on: bool) {
    crate::net::spawn(async move {
        let _ = tokio::task::spawn_blocking(move || {
            let opts = LoginItemOptions::new().app_id("Glint").display_name("Glint").arg(BACKGROUND);
            if let Err(e) = set_enabled_with(on, &opts) {
                eprintln!("[autostart] {e}");
            }
        })
        .await;
    });
}
