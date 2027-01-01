//! Copying a website (`--mirror`): following its links and saving what they lead to.

pub mod convert;
pub mod css;
pub mod html;
pub mod local_path;
pub mod types;

use url::Url;

use crate::config::Config;
use crate::error::WgetError;

/// Mirrors the site that `url` belongs to, as `config` asks.
///
/// # Errors
///
/// Returns [`WgetError`] if the first page cannot be fetched or the mirror cannot be written.
pub async fn run(url: &Url, config: &Config) -> Result<(), WgetError> {
    todo!()
}
