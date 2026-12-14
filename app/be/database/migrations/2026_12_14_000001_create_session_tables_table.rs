//! Migration S-18: bảng `session_tables` — bàn phụ được gộp vào một phiên (QR của bàn đó vào cùng phiên).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("session_tables", |table| {
            table.id();
            table.foreign_id("session_id").references("table_sessions").cascade_on_delete();
            table.foreign_id("table_id").references("tables");
            table.timestamps();
            table.index(["table_id"]);
            table.unique(["session_id", "table_id"]);
        })
        .await
}
