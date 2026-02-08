pub mod logging_middlewares;
pub use logging_middlewares::*;

use crate::app_state::AppState;
use axum::{Router, middleware::from_fn};

pub fn from_middlewares(routes: Router<AppState>) -> Router<AppState> {
    routes
        // Logging Middlewares
        .layer(from_fn(default_logging_middleware))
        .layer(from_fn(slow_request_logging_middleware))
}
