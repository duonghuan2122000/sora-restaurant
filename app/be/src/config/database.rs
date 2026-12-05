use laravel::config::database::Database;
use laravel::config::{self, Env};

/// Kết nối mặc định đọc từ DB_CONNECTION, DATABASE_URL (mysql://...), DB_MAX_CONNECTIONS.
#[config::section]
fn database(env: &Env) -> Database {
    Database::from_env(env)
}
