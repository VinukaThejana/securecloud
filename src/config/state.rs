use crate::crypto;

use super::ENV;
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub master_key: [u8; 32],
}

impl AppState {
    pub async fn new() -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&ENV.database_url)
            .await
            .expect("failed to connect to database");
        let master_key =
            crypto::load_master_key().expect("failed to load master key from environment variable");

        Self { pool, master_key }
    }
}
