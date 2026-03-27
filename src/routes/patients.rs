use crate::{config::state::AppState, handler::patient};
use axum::{
    Router,
    routing::{delete, get, post},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(patient::create))
        .route("/", get(patient::list))
        .route("/{id}", get(patient::get_by_id))
        .route("/{id}", delete(patient::delete_by_id))
}
