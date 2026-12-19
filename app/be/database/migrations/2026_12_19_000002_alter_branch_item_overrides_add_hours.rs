//! Migration E-09: thêm `time_from`, `time_to` vào `branch_item_overrides` — khung giờ bán riêng của chi nhánh
//! (NULL = dùng khung giờ của món chung).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("branch_item_overrides", |table| {
            table.string("time_from").nullable();
            table.string("time_to").nullable();
        })
        .await
}
