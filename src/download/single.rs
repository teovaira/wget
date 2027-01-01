//! Downloading one address and reporting each stage of it.

use url::Url;

use crate::config::Config;
use crate::error::WgetError;

/// Downloads `url` as `config` asks.
///
/// # Errors
///
/// Returns [`WgetError`] if the file cannot be fetched or saved.
pub async fn run(url: &Url, config: &Config) -> Result<(), WgetError> {
    todo!()
}
