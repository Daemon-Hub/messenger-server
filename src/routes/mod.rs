pub mod user_routes;

use crate::app_state::AppState;
use axum::Router;

pub fn create_routes() -> Router<AppState> {
    Router::new().nest("/api/users", user_routes::user_routes())
}
