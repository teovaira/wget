//! Showing how far a download has got. Downloads report to a trait, so that the same code works
//! with a bar on screen and with no display at all.

/// Something that is told how a download advances.
pub trait ProgressSink: Send {
    /// Reports how many bytes have been received so far in total, not the size of the last piece.
    fn update(&mut self, received: u64);

    /// Reports that the download has ended.
    fn finish(&mut self);
}

/// The progress bar of a single download.
pub struct ProgressBar;

impl ProgressBar {
    /// Creates a bar for a download of `total` bytes, or of unknown size.
    pub fn new(total: Option<u64>) -> Self {
        Self
    }
}

impl ProgressSink for ProgressBar {
    fn update(&mut self, received: u64) {}

    fn finish(&mut self) {}
}

/// Shows nothing; for logs, lists and mirrors.
pub struct Silent;

impl ProgressSink for Silent {
    fn update(&mut self, received: u64) {}

    fn finish(&mut self) {}
}
