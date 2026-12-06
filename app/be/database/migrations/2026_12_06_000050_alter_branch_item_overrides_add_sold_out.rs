//! Migration E-05: thêm `sold_out` vào `branch_item_overrides` — món Tạm hết riêng từng chi nhánh.
//! Tách khỏi `enabled` (E-01): tắt bán là quyết định của quản lý, Tạm hết là báo nhanh của staff/bếp.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("branch_item_overrides", |table| {
            table.boolean("sold_out").default(false);
        })
        .await
}
