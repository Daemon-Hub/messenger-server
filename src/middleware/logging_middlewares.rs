use axum::{extract::Request, middleware::Next, response::Response};
use std::time::Instant;
use tracing::{error, info, warn};

// Основной логирующий middleware
pub async fn default_logging_middleware(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();

    let response = next.run(request).await;

    let status = response.status();

    let log_msg: String = format!("{} {} {}", uri, method, status);

    if status.is_success() || status.is_informational() {
        info!("{}", log_msg);
    } else if status.is_redirection() {
        warn!("{}", log_msg);
    } else {
        error!("{}", log_msg);
    }

    response
}

// Middleware для логирования медленных запросов
pub async fn slow_request_logging_middleware(request: Request, next: Next) -> Response {
    let start_time = Instant::now();
    let method = request.method().clone();
    let uri = request.uri().clone();

    let response = next.run(request).await;
    let duration = start_time.elapsed();

    if duration.as_secs() >= 1 {
        warn!("Slow request detected {} {} {:?}", uri, method, duration,);
    }

    response
}
