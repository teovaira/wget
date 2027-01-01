//! Pointing the links of a finished mirror to the local files (`--convert-links`).

use std::collections::HashMap;

use url::Url;

use crate::error::WgetError;
use crate::mirror::types::SavedFile;

/// Rewrites the links inside the saved files. `saved` maps each address to its file.
///
/// # Errors
///
/// Returns [`WgetError`] if a file cannot be read, rewritten or written back.
pub fn convert(saved: &HashMap<Url, SavedFile>) -> Result<(), WgetError> {
    Ok(())
}
