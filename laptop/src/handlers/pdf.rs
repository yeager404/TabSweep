use std::path::Path;

use crate::desktop::opener::Opener;
use crate::error::TabSweepError;

/// Opens a pdf in the default PDF app 
pub fn handle(path: &Path, opener: &dyn Opener) -> Result<(), TabSweepError> {
    opener.open(path.as_os_str())
}
