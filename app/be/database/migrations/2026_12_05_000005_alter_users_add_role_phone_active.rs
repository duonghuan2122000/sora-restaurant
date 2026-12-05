//! Migration N-09: mở rộng bảng `users` của spike N-01 — thêm `phone`, `role`, `active`;
//! `email` thành nullable (người dùng cần ít nhất phone hoặc email, do tầng nghiệp vụ kiểm tra).
//! Giữ `password` và `remember_token` để không phá luồng đăng nhập hiện có.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("email").nullable().change();
            table.string("phone").nullable().unique();
            table
                .enumeration("role", ["owner", "manager", "staff", "kitchen"])
                .default("staff");
            table.boolean("active").default(true);
        })
        .await
}
