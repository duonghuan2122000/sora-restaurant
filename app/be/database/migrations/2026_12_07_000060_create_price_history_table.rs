//! Migration Q-01: bảng `price_history` — lịch sử đổi giá chung (`branch_id` null) và giá riêng chi nhánh.
//! Chỉ ghi khi giá thực sự thay đổi; không xóa theo món/chi nhánh để giữ lịch sử (phục vụ Q-02).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_history", |table| {
            table.id();
            table.foreign_id("item_id").references("menu_items");
            table.foreign_id("branch_id").nullable().references("branches").null_on_delete();
            table.big_integer("old_price").unsigned().nullable();
            table.big_integer("new_price").unsigned();
            table.foreign_id("changed_by").references("users");
            table.timestamp("changed_at");
            table.index(["item_id", "branch_id", "changed_at"]);
        })
        .await
}
