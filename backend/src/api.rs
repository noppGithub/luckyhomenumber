//! HTTP API served by Axum.

use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::homenumber::check;

/// Longest address the API accepts, in characters.
pub const MAX_ADDRESS_CHARS: usize = 200;

#[derive(Debug, Deserialize)]
pub struct CheckParams {
    pub address: Option<String>,
}

/// Build the router: `GET /api/check?address=1488/186` and `GET /health`.
pub fn router() -> Router {
    Router::new()
        .route("/api/check", get(check_handler))
        .route("/health", get(|| async { "ok" }))
}

async fn check_handler(Query(params): Query<CheckParams>) -> Response {
    let address = params.address.unwrap_or_default();
    let address = address.trim();
    if address.is_empty() {
        return error(
            StatusCode::BAD_REQUEST,
            "You have to specify your home address e.g. 1314/123",
        );
    }
    if address.chars().count() > MAX_ADDRESS_CHARS {
        return error(StatusCode::BAD_REQUEST, "That address is too long");
    }
    Json(check(address)).into_response()
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}
