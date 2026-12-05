//! Seeder dữ liệu mẫu (N-11): mỗi làn một seeder, seeder tổng chỉ gọi lần lượt.
//! Chỉ dùng cho phát triển/thử nghiệm; mật khẩu mẫu xem `users.rs`.
use laravel::db::seeder;

mod branches;
mod users;

pub use branches::branches;
pub use users::{SAMPLE_PASSWORD, users};

/// Seeder mặc định: thương hiệu + chi nhánh, rồi người dùng. Chạy lại được, không tạo trùng.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    branches().await?;
    users().await?;

    Ok(())
}
