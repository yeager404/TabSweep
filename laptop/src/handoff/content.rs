use std::path::PathBuf;

use url::Url;

/// Something that has been checked and is safe to open
#[derive(Debug, PartialEq)]
pub enum Content {
    Link(Url),
    YouTube(Url),
    Pdf(PathBuf),
}
