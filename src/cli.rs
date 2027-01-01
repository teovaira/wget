//! Reading the command line and rejecting flags that do not go together.

use crate::config::Config;
use crate::error::WgetError;

/// Turns the whole command line, program name first, into a [`Config`]. `log_mode` says whether
/// the output goes to the log.
///
/// # Errors
///
/// Returns [`WgetError::Usage`] if the flags or their values are wrong.
pub fn parse(args: Vec<String>, log_mode: bool) -> Result<Config, WgetError> {
    todo!()
}
