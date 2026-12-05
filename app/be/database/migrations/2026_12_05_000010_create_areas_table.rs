//! Migration D-01: bảng `areas` — khu vực của chi nhánh (Tầng 1, Sân vườn...).
//! `name_key` là tên chữ thường; unique theo chi nhánh để chặn trùng tên cả khi hai yêu cầu đến cùng lúc
//! (khu vực xóa cứng nên không vướng xóa mềm). `sort` là thứ tự hiển thị 1..n trong chi nhánh.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("areas", |table| {
            table.id();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("name_key");
            table.integer("sort").unsigned().default(0);
            table.timestamps();
            table.unique(["branch_id", "name_key"]);
            table.index(["branch_id", "sort"]);
        })
        .await
}
