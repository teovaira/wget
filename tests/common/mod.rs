//! Helpers shared by the end-to-end tests: running the program and serving a local test website.

#![allow(dead_code, unused_variables)]

use std::path::Path;
use std::process::Output;
use std::time::Duration;

use url::Url;
use wiremock::MockServer;

/// Runs the built program in `directory`, which also serves as the home folder.
pub fn run_wget(directory: &Path, args: &[&str]) -> Output {
    todo!()
}

/// Starts a local website from a list of paths, content types and bodies.
pub async fn start_site(files: &[(&str, &str, &[u8])]) -> MockServer {
    todo!()
}

/// Starts a server that sends exactly the bytes of `response`.
pub async fn raw_server(response: Vec<u8>) -> Url {
    todo!()
}

/// Starts a server that sends the headers at once and `body` slowly, waiting `pause` between
/// parts.
pub async fn slow_server(body: Vec<u8>, pause: Duration) -> Url {
    todo!()
}
