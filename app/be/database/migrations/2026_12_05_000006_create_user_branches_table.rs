//! Migration N-09: bảng `user_branches` — chi nhánh được giao cho người dùng.
//! `station` chỉ có ý nghĩa với vai trò bếp; danh mục giá trị do hạng mục bếp/menu quy định.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_branches", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.string("station").nullable();
            table.timestamps();
            table.unique(["user_id", "branch_id"]);
        })
        .await
}
