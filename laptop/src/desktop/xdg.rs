use std::ffi::OsStr;
use std::process::Command;
use std::os::unix::process::CommandExt;

use super::opener::Opener;
use crate::error::TabSweepError;

/// Opens things with `xdg-open`, which works on most Linux desktops.
pub struct XdgOpener;

impl Opener for XdgOpener {
    fn open(&self, target: &OsStr) -> Result<(), TabSweepError> {
        let status = Command::new("xdg-open")
            .arg(target)
            .process_group(0)
            .status()
            .map_err(TabSweepError::OpenerNotStarted)?;

        if status.success() {
            Ok(())
        } else {
            Err(TabSweepError::OpenFailed(status))
        }
    }
}
