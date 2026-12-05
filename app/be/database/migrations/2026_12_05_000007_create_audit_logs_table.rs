//! Migration N-10: bảng `audit_logs` — nhật ký thao tác nhạy cảm (chỉ ghi thêm).
//! `branch_id`/`user_id` nullable và đặt NULL khi bị xóa để giữ lịch sử.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.foreign_id("branch_id").nullable().references("branches").null_on_delete();
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.string("action");
            table.string("entity");
            table.string("entity_id").nullable();
            table.json("before").nullable();
            table.json("after").nullable();
            table.timestamp("at").use_current();
            table.index(["branch_id", "at"]);
            table.index(["entity", "entity_id"]);
        })
        .await
}
