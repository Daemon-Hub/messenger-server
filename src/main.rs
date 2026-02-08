mod app_state;
mod config;
mod dto;
mod middleware;
mod models;
mod routes;
mod services;

use app_state::AppState;
use middleware::from_middlewares;
use routes::create_routes;

use tower_http::cors::{Any, CorsLayer};

use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    setup_logging();

    let state: AppState = AppState::new().await.unwrap();

    let cors: CorsLayer = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app: axum::Router = from_middlewares(create_routes())
        .layer(cors)
        .with_state(state);

    let listener: tokio::net::TcpListener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();

    println!(
        "🚀 Server running on http://{}",
        listener.local_addr().unwrap()
    );

    axum::serve(listener, app).await.unwrap();
}

fn setup_logging() {
    let _ = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=off"));

    fmt()
        //.with_env_filter(env_filter)
        .pretty()
        .with_target(false)
        .with_file(false)
        .with_line_number(false)
        .with_thread_ids(false)
        .with_timer(ChronoLocal::new("%d.%m.%Y %H:%M:%S".to_string()))
        .init();
}
