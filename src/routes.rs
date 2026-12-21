use axum::{Router, routing::get};

use crate::handlers::books;
use crate::state::AppState;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/api/books", get(books::get_all).post(books::create))
        .route(
            "/api/books/{id}",
            get(books::get_one).put(books::update).delete(books::remove),
        )
        .with_state(state)
}

async fn root() -> &'static str {
    "Server is alive!"
}

async fn health() -> &'static str {
    "Server is healthy."
}
