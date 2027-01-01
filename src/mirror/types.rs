//! What the crawl records about each saved file, which link conversion reads afterwards.

use std::path::PathBuf;

use url::Url;

/// What a saved file contains, which decides how its links are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    /// A web page.
    Html,
    /// A style sheet.
    Css,
    /// Anything without links to follow.
    Other,
}

/// One file of a mirrored site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFile {
    /// Where the file is on disk.
    pub path: PathBuf,
    /// What the file contains.
    pub kind: DocKind,
    /// The address it came from after redirects; its relative links start here.
    pub final_url: Url,
}
