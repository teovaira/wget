//! Downloading every address of a list file (`-i`) at the same time.

use std::path::Path;

use crate::config::Config;
use crate::error::WgetError;

/// Downloads the addresses listed in `list`, one per line.
///
/// # Errors
///
/// Returns [`WgetError`] if the list cannot be read or a download fails.
pub async fn run(list: &Path, config: &Config) -> Result<(), WgetError> {
    todo!()
}
