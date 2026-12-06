//! H-01: bảng `order_batches` — một lượt gọi món trong phiên bàn (khách hoặc nhân viên gửi).
//! `source`: guest / staff. `status`: pending (chờ nhân viên xác nhận) → confirmed.
//! `idempotency_key` unique toàn hệ thống: chống tạo trùng khi khách bấm Gửi nhiều lần (BR-03).
//! Không xóa lượt gọi khi phiên đóng: giữ lịch sử đơn (`table_sessions` không cascade xuống đây).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_batches", |table| {
            table.id();
            table.foreign_id("session_id").references("table_sessions");
            table.string("idempotency_key");
            table.string("source").default("guest");
            table.string("status").default("pending");
            table.text("note").nullable();
            table.foreign_id("confirmed_by").nullable().references("users").null_on_delete();
            table.timestamp("confirmed_at").nullable();
            table.timestamps();
            table.unique(["idempotency_key"]);
            table.index(["session_id", "status"]);
        })
        .await
}
