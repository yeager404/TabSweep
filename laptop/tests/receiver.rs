use std::ffi::OsStr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

use tabsweep::desktop::opener::Opener;
use tabsweep::error::TabSweepError;
use tabsweep::handoff::dispatcher::Dispatcher;
use tabsweep::receiver::server::router;

const LINK: &str = include_str!("../../contract/v1/link.json");
const YOUTUBE: &str = include_str!("../../contract/v1/youtube.json");

/// Writes down what it was asked to open, and opens nothing.
#[derive(Clone, Default)]
struct FakeOpener {
    opened: Arc<Mutex<Vec<String>>>,
}

impl Opener for FakeOpener {
    fn open(&self, target: &OsStr) -> Result<(), TabSweepError> {
        let target = target.to_string_lossy().into_owned();
        self.opened.lock().unwrap().push(target);
        Ok(())
    }
}

/// A receiver, and the list of everything it opens.
fn receiver() -> (Router, Arc<Mutex<Vec<String>>>) {
    let opener = FakeOpener::default();
    let opened = opener.opened.clone();

    (router(Dispatcher::new(Box::new(opener))), opened)
}

/// Sends one message and returns the reply.
async fn send(app: Router, content_type: &str, body: &str) -> (StatusCode, Value) {
    let request = Request::post("/v1/handoffs")
        .header("content-type", content_type)
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn opens_a_link() {
    let (app, opened) = receiver();

    let (status, reply) = send(app, "application/json", LINK).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["status"], "opened");
    assert_eq!(*opened.lock().unwrap(), ["https://fedoraproject.org/"]);
}

#[tokio::test]
async fn opens_a_youtube_video() {
    let (app, opened) = receiver();

    let (status, _) = send(app, "application/json", YOUTUBE).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(*opened.lock().unwrap(), ["https://youtu.be/dQw4w9WgXcQ"]);
}

#[tokio::test]
async fn refuses_a_dangerous_link_and_opens_nothing() {
    let (app, opened) = receiver();
    let message = LINK.replace("https://fedoraproject.org/", "file:///etc/passwd");

    let (status, reply) = send(app, "application/json", &message).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(reply["error"], "invalid_link");
    assert!(opened.lock().unwrap().is_empty());
}

#[tokio::test]
async fn refuses_a_message_that_is_not_labelled_as_json() {
    let (app, opened) = receiver();

    let (status, reply) = send(app, "text/plain", LINK).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(reply["error"], "invalid_message");
    assert!(opened.lock().unwrap().is_empty());
}
