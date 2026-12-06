//! Migration G-01: bảng `service_requests` — yêu cầu khách gửi tới nhân viên (gọi nhân viên / xin vật dụng / khác).
//! `type`: call_staff / need_item / other. `status`: pending ban đầu, xử lý tiếp ở G-03 (acknowledged/resolved/cancelled).
//! Chặn trùng loại đang mở và chống spam 30 giây tính theo `session_id` (một bàn tại một thời điểm chỉ có tối đa
//! một phiên `open`, xem docs/nghiep-vu.md mục 8 và `.specify/specs/G-01/plan.md`).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("service_requests", |table| {
            table.id();
            table.foreign_id("session_id").references("table_sessions").cascade_on_delete();
            table.string("type");
            table.text("note").nullable();
            table.string("status").default("pending");
            table.foreign_id("handled_by").nullable().references("users").null_on_delete();
            table.timestamp("handled_at").nullable();
            table.timestamps();
            table.index(["session_id", "type", "status"]);
        })
        .await
}
