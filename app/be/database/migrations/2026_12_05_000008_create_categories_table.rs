//! Migration C-01: bảng `categories` — danh mục menu (`branch_id` null = chung).
//! Khung giờ lưu chuỗi `HH:MM` (đủ cả hai đầu hoặc cùng null); xóa mềm bằng `deleted_at`.
//! `name_key` là tên chữ thường để kiểm trùng; không đặt unique vì xóa mềm cần dùng lại tên.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("branch_id").nullable().references("branches").null_on_delete();
            table.string("name");
            table.string("name_key");
            table.integer("sort").unsigned().default(0);
            table.boolean("visible").default(true);
            table.string("time_from").nullable();
            table.string("time_to").nullable();
            table.timestamp("deleted_at").nullable();
            table.timestamps();
            table.index(["deleted_at", "sort"]);
            table.index(["name_key"]);
        })
        .await
}
