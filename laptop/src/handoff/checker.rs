use super::content::Content;
use crate::error::TabSweepError;
use std::path::Path;
use url::Url;

/// turns raw text into checked `Content`, or explains why it can't.
pub fn check(input: &str) -> Result<Content, TabSweepError> {
    if input.contains("://") {
        Ok(Content::Link(check_link(input)?))
    } else {
        check_pdf(Path::new(input))
    }
}

/// accepts web addresses only
pub fn check_link(input: &str) -> Result<Url, TabSweepError> {
    let url = Url::parse(input)?;

    match url.scheme() {
        "http" | "https" => Ok(url),
        other => Err(TabSweepError::UnsupportedScheme(other.to_string())),
    }
}

pub fn check_pdf(path: &Path) -> Result<Content, TabSweepError> {
    // Turns "notes.pdf" into "/home/yeager404/notes.pdf".
    // Fails if it isn't there.
    let full_path = path
        .canonicalize()
        .map_err(|source| TabSweepError::FileUnavailable {
            path: path.to_path_buf(),
            source,
        })?;

    let has_pdf_extension = full_path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));

    if full_path.is_file() && has_pdf_extension {
        Ok(Content::Pdf(full_path))
    } else {
        Err(TabSweepError::NotAPdf(full_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_youtube_link() {
        let input = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
        let expected = Content::Link(Url::parse(input).unwrap());

        assert_eq!(check(input).unwrap(), expected);
    }

    #[test]
    fn refuses_links_that_are_not_web_pages() {
        let result = check("file:///etc/passwd");

        assert!(matches!(result, Err(TabSweepError::UnsupportedScheme(_))));
    }

    #[test]
    fn refuses_a_broken_link() {
        let result = check("https://");
        assert!(matches!(result, Err(TabSweepError::InvalidLink { .. })));
    }

    #[test]
    fn reports_a_missing_file() {
        let result = check("no-such-file.pdf");
        assert!(matches!(result, Err(TabSweepError::FileUnavailable { .. })));
    }

    #[test]
    fn refuses_a_file_that_is_not_a_pdf() {
        let result = check("Cargo.toml");
        assert!(matches!(result, Err(TabSweepError::NotAPdf(_))));
    }
}
