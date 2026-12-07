use laravel::db::{self, seeder};
use laravel::hash;

/// Mật khẩu mẫu của cả 4 tài khoản — CHỈ dùng cho phát triển/thử nghiệm.
pub const SAMPLE_PASSWORD: &str = "password";

type Sample = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
);

/// 4 tài khoản mẫu (mỗi vai trò một) và phân công chi nhánh. Bỏ qua bản ghi đã có.
#[seeder]
pub async fn users() -> laravel::Result<()> {
    super::branches().await?;

    // (email, phone, tên, vai trò, các chi nhánh được giao)
    let samples: [Sample; 4] = [
        ("owner@sora.test", "0900000001", "Chủ chuỗi", "owner", &[]),
        (
            "manager@sora.test",
            "0900000002",
            "Quản lý",
            "manager",
            &["sora-q1", "sora-q3"],
        ),
        ("staff@sora.test", "0900000003", "Nhân viên", "staff", &["sora-q1"]),
        ("kitchen@sora.test", "0900000004", "Bếp", "kitchen", &["sora-q1"]),
    ];

    for (email, phone, name, role, branch_codes) in samples {
        let existing = db::query!("SELECT id FROM users WHERE email = {email}")
            .select_one()
            .await?;
        if existing.is_none() {
            let password = hash::make(SAMPLE_PASSWORD).await?;
            db::query!(
                "INSERT INTO users (name, email, phone, role, active, password, created_at, updated_at) VALUES ({name}, {email}, {phone}, {role}, true, {password}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }
        let user_id: i64 = db::query!("SELECT id FROM users WHERE email = {email}")
            .select_one()
            .await?
            .expect("người dùng mẫu đã tồn tại")
            .try_get::<i64>("id")?;

        for &code in branch_codes {
            let branch_id: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
                .select_one()
                .await?
                .expect("chi nhánh mẫu đã được tạo")
                .try_get::<i64>("id")?;
            let assigned =
                db::query!("SELECT id FROM user_branches WHERE user_id = {user_id} AND branch_id = {branch_id}")
                    .select_one()
                    .await?;
            if assigned.is_none() {
                db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user_id}, {branch_id})")
                    .insert()
                    .await?;
            }
        }
    }

    Ok(())
}
