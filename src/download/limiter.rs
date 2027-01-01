//! The speed limit (`--rate-limit`), shared by all downloads of a run.

/// Holds downloads back to a number of bytes a second. Clones share the same limit.
#[derive(Debug, Clone)]
pub struct RateLimiter;

impl RateLimiter {
    /// Creates a limiter for `limit` bytes a second, or one that never waits.
    pub fn new(limit: Option<u64>) -> Self {
        Self
    }

    /// Waits until `bytes` more may pass.
    pub async fn wait_for(&self, bytes: u64) {}

    /// Spends the allowance saved up while idle, so that a download does not start with a jump.
    pub async fn use_up_burst(&self) {}
}
