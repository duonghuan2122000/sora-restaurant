use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Ứng dụng dùng cho test: `#[laravel::test]` gọi hàm này cho mỗi test.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("FILESYSTEM_DISK", "local"),
        ])
    // Bật `.refresh_database()` khi có migration đầu tiên và database MySQL cho test.
}
