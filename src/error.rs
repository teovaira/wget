//! The one error type of the program, so that every failure can be passed up and reported the
//! same way.

use std::fmt;
use std::path::PathBuf;

use reqwest::StatusCode;

/// Everything that can stop a download or a mirror.
#[derive(Debug)]
pub enum WgetError {
    /// The flags or their values are wrong.
    Usage(String),
    /// A file or folder cannot be read or written.
    Io {
        /// The file or folder concerned.
        path: PathBuf,
        /// What the system reported.
        source: std::io::Error,
    },
    /// The server cannot be reached or the connection failed.
    Network(String),
    /// The server answered with a status other than 200.
    BadStatus(StatusCode),
    /// The download stopped before all the announced bytes arrived.
    Incomplete {
        /// Bytes the server announced.
        expected: u64,
        /// Bytes that arrived.
        received: u64,
    },
    /// A page cannot be read or rewritten.
    Html(String),
}

impl fmt::Display for WgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Network(message) => write!(f, "network error: {message}"),
            Self::BadStatus(status) => write!(f, "the server answered {status}"),
            Self::Incomplete { expected, received } => write!(
                f,
                "the download stopped early: {received} of {expected} bytes received"
            ),
            Self::Html(message) => write!(f, "cannot process the page: {message}"),
        }
    }
}

impl std::error::Error for WgetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_message_gives_received_then_expected() {
        let error = WgetError::Incomplete {
            expected: 100,
            received: 40,
        };

        assert_eq!(
            error.to_string(),
            "the download stopped early: 40 of 100 bytes received"
        );
    }

    #[test]
    fn only_a_file_error_has_a_source() {
        let file_error = WgetError::Io {
            path: PathBuf::from("file"),
            source: std::io::Error::other("disk full"),
        };
        let usage_error = WgetError::Usage(String::new());

        let sources = (
            std::error::Error::source(&file_error).map(ToString::to_string),
            std::error::Error::source(&usage_error).map(ToString::to_string),
        );

        assert_eq!(sources, (Some("disk full".to_string()), None));
    }
}
