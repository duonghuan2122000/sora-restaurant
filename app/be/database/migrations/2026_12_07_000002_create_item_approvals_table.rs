//! Migration P-01: bảng `item_approvals` — lịch sử mỗi lần gửi duyệt món riêng chi nhánh hoặc
//! sửa món đã duyệt (mục 4.7, 8 docs/nghiep-vu.md). `decision`/`decided_by`/`decided_at` chỉ có
//! giá trị sau khi Owner quyết định; `reject_reason` chỉ dùng khi từ chối (kiểm tra ở tầng ứng
//! dụng, không ép ở CSDL).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("item_approvals", |table| {
            table.id();
            table.foreign_id("item_id").references("menu_items");
            table.text("proposed");
            table.foreign_id("submitted_by").references("users");
            table.timestamp("submitted_at").use_current();
            table.string("decision").nullable();
            table.foreign_id("decided_by").nullable().references("users").null_on_delete();
            table.timestamp("decided_at").nullable();
            table.text("reject_reason").nullable();
            table.timestamps();
            table.index(["item_id"]);
        })
        .await
}
