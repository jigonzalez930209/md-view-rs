//! macOS integration for MD View. Every function is a no-op on other platforms.

#[cfg(target_os = "macos")]
mod open_documents;
#[cfg(target_os = "macos")]
mod quit;

use std::path::PathBuf;

/// Start receiving files opened from Finder, the Dock, or `open`; call once on the main thread
/// before the event loop runs. `wake` asks the UI to look at [`take_opened_paths`].
pub fn install_open_documents(wake: impl Fn() + Send + Sync + 'static) {
    #[cfg(target_os = "macos")]
    open_documents::install(wake);
    #[cfg(not(target_os = "macos"))]
    let _ = wake;
}

/// The files macOS asked the app to open since the last call.
pub fn take_opened_paths() -> Vec<PathBuf> {
    #[cfg(target_os = "macos")]
    return open_documents::take_paths();
    #[cfg(not(target_os = "macos"))]
    Vec::new()
}

/// Whether macOS asked to quit (⌘Q, Quit in the Dock, logging out) since the last call. The
/// request was refused: close the window to ask about unsaved work.
pub fn take_quit_request() -> bool {
    #[cfg(target_os = "macos")]
    return quit::take_request();
    #[cfg(not(target_os = "macos"))]
    false
}

/// Quit the way macOS expects once closing is allowed. `true` means the process will end on its
/// own and the window close must be cancelled; `false` means close the window as usual.
pub fn terminate() -> bool {
    #[cfg(target_os = "macos")]
    return quit::terminate();
    #[cfg(not(target_os = "macos"))]
    false
}
