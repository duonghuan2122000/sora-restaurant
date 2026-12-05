//! Migration C-03: bảng `menu_items` — món ăn (`branch_id` null = menu chung).
//! Tiền là số nguyên VNĐ không âm; xóa mềm bằng `deleted_at`. `name_key` là tên chữ thường để kiểm trùng
//! trong cùng danh mục (không đặt unique vì xóa mềm cần dùng lại tên).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menu_items", |table| {
            table.id();
            table.foreign_id("branch_id").nullable().references("branches").null_on_delete();
            table.foreign_id("category_id").references("categories");
            table.string("name");
            table.string("name_key");
            table.big_integer("price").unsigned().default(0);
            table.big_integer("compare_price").unsigned().nullable();
            table.text("description").nullable();
            table.string("labels").nullable();
            table.string("station").default("kitchen");
            table.string("status").default("on_sale");
            table.string("time_from").nullable();
            table.string("time_to").nullable();
            table.integer("sort").unsigned().default(0);
            table.timestamp("deleted_at").nullable();
            table.timestamps();
            table.index(["category_id", "deleted_at", "sort"]);
            table.index(["name_key"]);
        })
        .await
}
