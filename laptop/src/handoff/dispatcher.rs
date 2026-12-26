use super::content::Content;
use crate::desktop::opener::Opener;
use crate::error::TabSweepError;
use crate::handlers::{link, pdf, youtube};


/// Passes each kind of content to the handler that knows what to do with it.
pub struct Dispatcher {
    opener: Box<dyn Opener>,
}

impl Dispatcher {
    pub fn new(opener: Box<dyn Opener>) -> Self {
        Self {opener}
    }

    pub fn dispatch(&self, content:&Content) -> Result<(), TabSweepError> {
        let opener = self.opener.as_ref();

        match content {
            Content::Link(url) => link::handle(url, opener),
            Content::YouTube(url) => youtube::handle(url, opener),
            Content::Pdf(path) => pdf::handle(path, opener),
        }
    }
}
