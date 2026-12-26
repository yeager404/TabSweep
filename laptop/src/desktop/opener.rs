use crate::error::TabSweepError;
use std::ffi::OsStr;

/// Anything that can open a link or file in the user's default app.
pub trait Opener: Send + Sync {
    fn open(&self, target: &OsStr) -> Result<(), TabSweepError>;
}
