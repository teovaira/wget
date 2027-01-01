//! Where a downloaded file goes: its name, its folder and how that place is shown to the user.

use std::path::{Path, PathBuf};

use url::Url;

use crate::config::DEFAULT_FILE_NAME;
use crate::error::WgetError;

/// The place a download is saved to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    /// The path to write to.
    pub path: PathBuf,
    /// The same place as it is shown on screen, such as `./meme.jpg`.
    pub shown: String,
}

/// Replaces a leading `~` in `directory` with the `home` folder.
pub fn expand_tilde(directory: &str, home: &Path) -> PathBuf {
    todo!()
}

/// Returns the file name an address is saved under.
pub fn file_name_from_url(url: &Url) -> String {
    todo!()
}

/// Works out where a download from `url` is saved, given the `-O` name and the `-P` folder.
///
/// # Errors
///
/// Returns [`WgetError::Io`] if a needed folder cannot be created.
pub fn destination(
    url: &Url,
    output_name: Option<&str>,
    directory: Option<&str>,
) -> Result<Destination, WgetError> {
    let name = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_FILE_NAME);
    Ok(Destination {
        path: PathBuf::from(name),
        shown: format!("./{name}"),
    })
}
