//! Small runtime facts shared by every layer.

/// The id the desktop knows this application by.
///
/// On Linux it is the name of the menu entry without its `.desktop` suffix, and
/// the window has to carry the same id so the dock groups it with the entry
/// instead of drawing a placeholder. Windows has no equivalent and ignores it.
pub const APP_ID: &str = "capture-button";

/// Whether this process is a test run or was started with `--test-mode`.
///
/// Test mode keeps settings in a separate registry key / data directory and
/// skips the update check unless a feed is given.
pub fn test_mode() -> bool {
    cfg!(test) || std::env::args().any(|arg| arg == "--test-mode")
}
