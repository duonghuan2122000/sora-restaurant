//! Migration F-01: bảng `table_sessions` — phiên gọi món của một bàn (BR-15: một bàn chỉ có một phiên mở).
//! `status`: open / closed / void. `token` là mã phiên ngẫu nhiên, unique toàn hệ thống (khách giữ trong trình duyệt).
//! Phiên đóng chỉ đổi `status` và `closed_at`; không xóa để giữ lịch sử đơn.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("table_sessions", |table| {
            table.id();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.foreign_id("table_id").references("tables");
            table.string("token");
            table.string("status").default("open");
            table.timestamp("opened_at").nullable();
            table.timestamp("closed_at").nullable();
            table.big_integer("items_total").unsigned().default(0);
            table.foreign_id("closed_by").nullable().references("users").null_on_delete();
            table.timestamps();
            table.unique(["token"]);
            table.index(["table_id", "status"]);
            table.index(["branch_id", "status"]);
        })
        .await
}
