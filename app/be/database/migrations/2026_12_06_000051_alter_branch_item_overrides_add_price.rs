//! Migration E-03: thêm `price` vào `branch_item_overrides` — giá riêng của chi nhánh (null = dùng giá chung).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("branch_item_overrides", |table| {
            table.big_integer("price").nullable();
        })
        .await
}
