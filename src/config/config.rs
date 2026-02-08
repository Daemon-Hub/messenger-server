use dotenvy::Error;
use serde::Deserialize;
use std::env;

#[derive(Deserialize, Debug, Clone)]
pub struct Settings {
    pub database_url: String,
    // pub REDIS_HOST: String,
    // pub REDIS_PORT: String,
}

impl Settings {
    pub fn new() -> Result<Self, Error> {
        match dotenvy::dotenv() {
            Err(e) => Err(e),
            Ok(_) => Ok(Self {
                database_url: env::var("DATABASE_URL").unwrap(),
                // REDIS_HOST: env::var("REDIS_HOST").unwrap(),
                // REDIS_PORT: env::var("REDIS_PORT").unwrap(),
            }),
        }
    }
}
