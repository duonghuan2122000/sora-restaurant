//! Migration E-12: cờ `reopen_next_day` — món Tạm hết tự mở bán lại vào 00:00 giờ VN hôm sau.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("branch_item_overrides", |table| {
            table.boolean("reopen_next_day").default(false);
        })
        .await
}
