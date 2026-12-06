//! H-01: bảng `order_items` — từng món trong một lượt gọi, kèm snapshot tên/giá/tùy chọn tại lúc gọi.
//! Snapshot (`item_name_snapshot`, `unit_price_snapshot`, `options_snapshot`) để đổi giá/tên sau này không sửa đơn cũ.
//! `status`: pending / cooking / ready / served / cancelled. Mỗi mốc thời gian là một cột riêng (nullable),
//! ghi lần đầu đạt trạng thái đó; `created_at` là lúc gọi. Tiền là số nguyên VNĐ.
//! `item_id` không cascade: món gốc bị xóa mềm (BR-10) nhưng dòng đơn vẫn còn.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("batch_id").references("order_batches").cascade_on_delete();
            table.foreign_id("item_id").references("menu_items");
            table.string("item_name_snapshot");
            table.big_integer("unit_price_snapshot").unsigned();
            table.integer("qty").unsigned().default(1);
            table.json("options_snapshot").nullable();
            table.text("note").nullable();
            table.big_integer("line_total").unsigned();
            table.string("status").default("pending");
            table.text("cancel_reason").nullable();
            table.foreign_id("cancelled_by").nullable().references("users").null_on_delete();
            table.timestamp("confirmed_at").nullable();
            table.timestamp("cooking_at").nullable();
            table.timestamp("ready_at").nullable();
            table.timestamp("served_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();
            table.index(["batch_id", "status"]);
            table.index(["item_id"]);
        })
        .await
}
