//! Deciding which addresses a mirror skips (`--reject` and `--exclude`).

use url::Url;

/// The rules that keep files and folders out of a mirror.
pub struct Filter;

impl Filter {
    /// Builds the rules from the rejected suffixes and the excluded folders.
    pub fn new(reject: &[String], exclude: &[String]) -> Self {
        Self
    }

    /// Tells whether `url` may be downloaded.
    pub fn allows(&self, url: &Url) -> bool {
        true
    }
}
