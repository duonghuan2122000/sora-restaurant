//! Migration D-03: bảng `tables` — bàn của chi nhánh, mỗi bàn một `qr_token` ngẫu nhiên (unique toàn hệ thống).
//! `name_key` là tên chữ thường; unique theo chi nhánh để chặn trùng tên kể cả khi hai yêu cầu đến cùng lúc.
//! Bàn thuộc một khu vực của đúng chi nhánh đó; xóa khu vực còn bàn bị chặn (khóa ngoại không cascade).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tables", |table| {
            table.id();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.foreign_id("area_id").references("areas");
            table.string("name");
            table.string("name_key");
            table.integer("seats").unsigned().default(4);
            table.string("qr_token");
            table.boolean("active").default(true);
            table.timestamps();
            table.unique(["branch_id", "name_key"]);
            table.unique(["qr_token"]);
            table.index(["branch_id", "area_id"]);
        })
        .await
}
