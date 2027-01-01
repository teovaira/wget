//! What the user asked for, and the fixed values of the program. Every part reads these, so they
//! live in one place.

use std::path::PathBuf;

use url::Url;

/// Name of the log file of a background download.
pub const LOG_FILE: &str = "wget-log";
/// Environment variable that marks the process running in the background.
pub const BACKGROUND_ENV: &str = "WGET_BACKGROUND_CHILD";
/// File name used when an address has none.
pub const DEFAULT_FILE_NAME: &str = "index.html";
/// Format of the start and finish times: `yyyy-mm-dd hh:mm:ss`.
pub const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
/// Bytes in a kibibyte.
pub const KIB: u64 = 1024;
/// Bytes in a mebibyte.
pub const MIB: u64 = 1024 * 1024;
/// Bytes in a megabyte.
pub const MB: u64 = 1_000_000;
/// Bytes in a gigabyte.
pub const GB: u64 = 1_000_000_000;
/// How many files a mirror downloads at the same time.
pub const MAX_PARALLEL_DOWNLOADS: usize = 5;
/// The most bytes a speed-limited download lets through at once.
pub const LIMIT_BURST: u64 = 16 * KIB;

/// The kind of job to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Download one address.
    Single(Url),
    /// Download every address listed in a file.
    Batch(PathBuf),
    /// Copy a website.
    Mirror(Url),
}

/// The settings of one run, as given on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// What to do.
    pub command: Command,
    /// File name to save under (`-O`).
    pub output_name: Option<String>,
    /// Folder to save in (`-P`), exactly as typed.
    pub directory: Option<String>,
    /// Speed limit in bytes a second (`--rate-limit`).
    pub rate_limit: Option<u64>,
    /// Whether to continue in the background (`-B`).
    pub background: bool,
    /// Whether the output goes to the log: no progress bar and no blank line.
    pub log_mode: bool,
    /// File name suffixes a mirror skips (`--reject`).
    pub reject: Vec<String>,
    /// Folders a mirror skips (`--exclude`).
    pub exclude: Vec<String>,
    /// Whether a mirror rewrites links to point to the local copies (`--convert-links`).
    pub convert_links: bool,
}
