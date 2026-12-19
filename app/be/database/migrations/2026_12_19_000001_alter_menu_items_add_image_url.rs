//! Migration C-08: thêm `image_url` vào `menu_items` — đường dẫn ảnh món (null = không có ảnh).
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.string("image_url").length(500).nullable();
        })
        .await
}
