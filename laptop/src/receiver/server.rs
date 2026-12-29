use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task;

use super::message;
use crate::error::TabSweepError;
use crate::handoff;
use crate::handoff::dispatcher::{self, Dispatcher};

/// A message is only a label, so it never needs to be large.
const MAX_MESSAGE_BYTES: usize = 64 * 1024;

/// Listens for the tablet until the program is stopped.
pub async fn run(address: SocketAddr, dispatcher: Dispatcher) -> Result<(), TabSweepError> {
    let cannot_listen = |source| TabSweepError::CannotListen { address, source };
    let listener = TcpListener::bind(address).await.map_err(cannot_listen)?;
    println!("TabSweep is listening on http://{address}");

    axum::serve(listener, router(dispatcher))
        .await
        .map_err(cannot_listen)
}

/// Decides which function answers which request.
pub fn router(dispatcher: Dispatcher) -> Router {
    Router::new()
        .route("/v1/hello", get(hello))
        .route("/v1/handoffs", post(receive_handoff))
        .layer(DefaultBodyLimit::max(MAX_MESSAGE_BYTES))
        .with_state(Arc::new(dispatcher))
}

async fn hello() -> Json<Value> {
    Json(json!({"app": "tabsweep", "version": message::VERSION}))
}

async fn receive_handoff(State(dispatcher): State<Arc<Dispatcher>>, body: Result<Json<Value>, JsonRejection>,) -> Result<Json<Value>, TabSweepError> {
    let Json(json) = body.map_err(|error| TabSweepError::InvalidMessage(error.body_text()))?;
    let handoff = message::read(json)?;
    task::spawn_blocking(move || dispatcher.dispatch(&handoff.content))
        .await
        .map_err(|_| TabSweepError::HandlerCrashed)??;

   println!("Opened handoff {:?}", handoff.id);
   Ok(Json(json!({"id": handoff.id, "status": "opened"})))
}

impl IntoResponse for TabSweepError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::InvalidMessage(_) => (StatusCode::BAD_REQUEST, "invalid message"),
            Self::UnsupportedVersion(_) => (StatusCode::BAD_REQUEST, "unsupported_version"),
            Self::InvalidLink(_) | Self::UnsupportedScheme(_) => {
                (StatusCode::BAD_REQUEST, "invalid_link")
            }
            Self::UnsupportedType => (StatusCode::UNPROCESSABLE_ENTITY, "unsupported_type"),
            Self::OpenerNotStarted(_) | Self::OpenFailed(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "open_failed")
            }
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };
        eprintln!("Refused a handoff: {self}");
        (status, Json(json!({"error": code}))).into_response()
    }
}
