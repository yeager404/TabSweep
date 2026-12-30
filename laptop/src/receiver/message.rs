use serde::Deserialize;
use serde_json::Value;

use crate::error::TabSweepError;
use crate::handoff::checker;
use crate::handoff::content::Content;

/// The version of he message format this program understands.
pub const VERSION: u64 = 1;

/// One item sent by the tablet, checked and ready to open.
#[derive(Debug)]
pub struct Handoff {
    pub id: String,
    pub content:Content,
}

/// The message exactly as it arrives, before any checks
 #[derive(Deserialize)]
struct RawHandoff {
    id: String,
    content: RawContent,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum RawContent {
    Link { url: String,},
    YouTube { url: String, },
    #[serde(other)]
    Unknown,
}

/// Turns the tablet's JSON into a checked 'Handoff'
pub fn read(json:Value) -> Result<Handoff, TabSweepError> {
    match json["version"].as_u64(){
        Some(VERSION) => {}
        Some(other) => return Err(TabSweepError::UnsupportedVersion(other)),
        None => return Err(TabSweepError::InvalidMessage("no version number".into())),
    }


    let raw: RawHandoff = serde_json::from_value(json)
        .map_err(|error| TabSweepError::InvalidMessage(error.to_string()))?;

    let content = match raw.content {
        RawContent::Link {url} => Content::Link(checker::check_link(&url)?),
        RawContent::YouTube {url} => Content::YouTube(checker::check_link(&url)?),
        RawContent::Unknown => return Err(TabSweepError::UnsupportedType),
    };

    Ok(Handoff {
        id: raw.id,
        content,
    })
}

#[cfg(test)]
mod tests {

    use serde_json::json;
    use super::*;

    fn link_message(url: &str) -> Value {
        json!({
            "version": 1,
            "id": "abc",
            "content": { "type": "link", "url": url}
        })
    }

    #[test]
    fn reads_a_link() {
        let handoff = read(link_message("https://fedoraproject.org/")).unwrap();
        assert_eq!(handoff.id, "abc");
        assert!(matches!(handoff.content, Content::Link(_)));
    }

    #[test]
    fn refuses_a_local_file_sent_as_a_link() {
        for url in ["file:///etc/passwd", "/home/yeager404/Documents/AAPA.pdf"] {
            assert!(read(link_message(url)).is_err());
        }
    }

    #[test]
    fn refuses_a_newer_version_even_if_its_shape_changed() {
        let result = read(json!({"version": 2, "parcel": "something new"}));
        assert!(matches!(result, Err(TabSweepError::UnsupportedVersion(2))));
    }

    #[test]
    fn refuses_a_type_it_does_not_know() {
        let result = read(json!({
            "version": 1,
            "id": "abc",
            "content": { "type": "image", "name": "cat.png"}
        }));

        assert!(matches!(result, Err(TabSweepError::UnsupportedType)));
    }

    #[test]
    fn  refuses_a_message_with_a_missing_part() {
        let result = read(json!({"version": 1, "content": {"type": "link"}}));
        assert!(matches!(result, Err(TabSweepError::InvalidMessage(_))));
    }
}
