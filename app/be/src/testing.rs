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
            ("CACHE_STORE", "database"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("FILESYSTEM_DISK", "local"),
        ])
        // Mỗi test có một bản sao database riêng (đọc `DATABASE_URL` từ `.env.testing` hoặc `.env`), rollback khi test xong.
        .refresh_database()
}
