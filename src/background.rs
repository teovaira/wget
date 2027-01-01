//! Running a download in the background (`-B`), so that the terminal is free at once.

use crate::error::WgetError;

/// Tells whether this process is the one running in the background.
pub fn is_child() -> bool {
    false
}

/// Starts the program again in the background with `args`, which do not include the program name.
/// Its output and errors go to the log file in the current folder.
///
/// # Errors
///
/// Returns [`WgetError`] if the log file cannot be created or the process cannot be started.
pub fn start(args: &[String]) -> Result<(), WgetError> {
    todo!()
}
