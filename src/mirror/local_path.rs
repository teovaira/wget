//! Turning a web address into a file path inside the mirror folder.

use std::path::{Path, PathBuf};

use url::Url;

/// Returns the path under `root` for `url`, or `None` if no safe path exists.
pub fn local_path(root: &Path, url: &Url) -> Option<PathBuf> {
    todo!()
}
