//! The text of every message. The functions only build strings, so that the caller decides where
//! they are written and tests can compare them.

use chrono::{DateTime, Local};
use reqwest::StatusCode;
use url::Url;

/// The line that gives the start time.
pub fn start_line(time: DateTime<Local>) -> String {
    todo!()
}

/// The line that gives the server's status.
pub fn status_line(status: StatusCode) -> String {
    todo!()
}

/// The line that gives the size in bytes and in MB or GB, or says that it is unknown.
pub fn size_line(length: Option<u64>) -> String {
    todo!()
}

/// The line that names the place the file is saved to.
pub fn saving_line(shown: &str) -> String {
    todo!()
}

/// The line that reports a completed download.
pub fn downloaded_line(url: &Url) -> String {
    todo!()
}

/// The line that gives the finish time.
pub fn finished_line(time: DateTime<Local>) -> String {
    todo!()
}

/// The line that lists the sizes of the files of a list.
pub fn batch_sizes_line(lengths: &[Option<u64>]) -> String {
    todo!()
}

/// The line that reports one finished file of a list.
pub fn batch_file_line(name: &str) -> String {
    todo!()
}

/// The closing line of a list, with the downloaded addresses.
pub fn batch_done_line(urls: &[Url]) -> String {
    todo!()
}

/// The only line shown when a download goes to the background.
pub fn background_line() -> String {
    todo!()
}
