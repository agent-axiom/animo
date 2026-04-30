use axum::response::{IntoResponse, Response};

pub async fn live() -> Response {
    "ok".into_response()
}

pub async fn ready() -> Response {
    "ready".into_response()
}
