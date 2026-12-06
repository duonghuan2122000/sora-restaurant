//! Migration C-09: bảng `options` — lựa chọn cụ thể trong một nhóm tùy chọn.
//! `price_delta` là số nguyên VNĐ, có thể 0; xóa mềm bằng `deleted_at`.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("options", |table| {
            table.id();
            table.foreign_id("group_id").references("option_groups");
            table.string("name");
            table.integer("price_delta").default(0);
            table.boolean("sold_out").default(false);
            table.integer("sort").unsigned().default(0);
            table.timestamp("deleted_at").nullable();
            table.timestamps();
            table.index(["group_id", "deleted_at", "sort"]);
        })
        .await
}
