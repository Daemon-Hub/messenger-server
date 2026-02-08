use crate::config::Settings;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<DatabaseConnection>,
}

impl AppState {
    pub async fn new() -> Result<Self, DbErr> {
        let settings: Settings = Settings::new().unwrap();

        let mut opt = ConnectOptions::new(settings.database_url);
        opt.sqlx_logging(false);
        opt.sqlx_logging_level(log::LevelFilter::Off);

        let conn: DatabaseConnection = Database::connect(opt).await?;
        conn.ping().await?;

        println!("✅ Database pool created successfully");
        Ok(Self { db: Arc::new(conn) })
    }
}
