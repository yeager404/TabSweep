use url::Url;

use crate::desktop::opener::Opener;
use crate::error::TabSweepError;

/// Opens a youtube video in the default browser
pub fn handle(url: &Url, opener: &dyn Opener) -> Result<(), TabSweepError> {
    opener.open(url.as_str().as_ref())
}
