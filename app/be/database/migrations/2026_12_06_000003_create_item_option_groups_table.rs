//! Migration C-11: bảng `item_option_groups` — gắn nhóm tùy chọn dùng chung vào món (nhiều-nhiều, có thứ tự).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("item_option_groups", |table| {
            table.id();
            table.foreign_id("item_id").references("menu_items");
            table.foreign_id("group_id").references("option_groups");
            table.integer("sort").unsigned().default(0);
            table.timestamps();
            table.unique(["item_id", "group_id"]);
            table.index(["item_id", "sort"]);
        })
        .await
}
