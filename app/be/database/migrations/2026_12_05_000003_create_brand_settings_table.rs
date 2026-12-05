//! Migration N-08: bảng `brand_settings` — thông tin thương hiệu, một bản ghi duy nhất cho cả chuỗi.
//! Việc chỉ có một bản ghi do tầng nghiệp vụ (B-01) bảo đảm, không ràng buộc ở đây.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("brand_settings", |table| {
            table.id();
            table.string("name").nullable();
            table.string("logo_url").nullable();
            table.string("cover_url").nullable();
            table.string("brand_color").nullable();
            table.timestamps();
        })
        .await
}
