//! Migration E-01: bảng `branch_item_overrides` — ghi đè theo chi nhánh cho món của menu chung.
//! Một dòng cho mỗi cặp (chi nhánh, món); `enabled = false` là tạm ngừng bán món tại chi nhánh đó.
//! Các cột giá/khung giờ/trạng thái được thêm ở E-03, E-09 bằng migration riêng.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branch_item_overrides", |table| {
            table.id();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.foreign_id("item_id").references("menu_items");
            table.boolean("enabled").default(true);
            table.timestamps();
            table.unique(["branch_id", "item_id"]);
        })
        .await
}
