#[cfg(feature = "server")]
use std::env;


#[cfg(feature = "server")]
use sqlx::PgPool;
#[cfg(feature = "server")]
pub async fn init_db_pool()->PgPool{
    dotenvy::dotenv().ok();
    // 1. Load connection string from environment variable
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // 2. Build and connect to the pool asynchronously
    PgPool::connect(&db_url).await.expect("Failed to create a Postgres connection pool")

}
