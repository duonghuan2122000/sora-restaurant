//! Migration C-09: bảng `option_groups` — nhóm tùy chọn dùng chung cho nhiều món.
//! Không có `branch_id` (menu chung do Owner quản lý, không multi-tenant); xóa mềm bằng `deleted_at`.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("option_groups", |table| {
            table.id();
            table.string("name");
            table.integer("min_select").unsigned().default(0);
            table.integer("max_select").unsigned().default(1);
            table.integer("sort").unsigned().default(0);
            table.timestamp("deleted_at").nullable();
            table.timestamps();
            table.index(["deleted_at", "sort"]);
        })
        .await
}
