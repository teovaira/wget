//! Asking a server for a file and writing it to disk. All downloaded bytes are written here, so
//! that the speed limit applies to every kind of download.

use std::path::Path;

use reqwest::{Client, Response};
use url::Url;

use crate::download::limiter::RateLimiter;
use crate::error::WgetError;
use crate::output::progress::ProgressSink;

/// A file the server has agreed to send, with its body not yet read.
pub struct Remote {
    /// The address that answered, after redirects.
    pub final_url: Url,
    /// The type of content the server declares.
    pub content_type: Option<String>,
    /// The size the server declares.
    pub length: Option<u64>,
    /// The answer whose body is still to be read.
    pub response: Response,
}

/// Creates the HTTP client, which identifies itself to servers.
///
/// # Errors
///
/// Returns [`WgetError::Network`] if the client cannot be set up.
pub fn new_client() -> Result<Client, WgetError> {
    todo!()
}

/// Requests `url`, following redirects.
///
/// # Errors
///
/// Returns [`WgetError::Network`] if the server cannot be reached and [`WgetError::BadStatus`]
/// if the status is not 200.
pub async fn open(client: &Client, url: &Url) -> Result<Remote, WgetError> {
    todo!()
}

/// Writes the body of `remote` to `path` no faster than `limiter` allows, reporting to
/// `progress`, and returns the number of bytes written. The folder of `path` must exist.
///
/// # Errors
///
/// Returns [`WgetError::Io`] if the file cannot be written, [`WgetError::Network`] if the
/// connection fails and [`WgetError::Incomplete`] if the body ends early.
pub async fn save(
    remote: Remote,
    path: &Path,
    limiter: &RateLimiter,
    progress: &mut dyn ProgressSink,
) -> Result<u64, WgetError> {
    todo!()
}
