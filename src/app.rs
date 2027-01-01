//! Choosing what to run: a single download, a list, a mirror or a background start.

use crate::config::Config;
use crate::error::WgetError;

/// Runs the job that `config` describes.
///
/// # Errors
///
/// Returns the [`WgetError`] of the job that ran.
pub async fn run(config: Config) -> Result<(), WgetError> {
    todo!()
}
