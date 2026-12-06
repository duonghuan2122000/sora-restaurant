//! Migration B-07: thêm `kitchen_alert_minutes` vào `branches` — ngưỡng (phút) để thẻ đơn trên
//! màn bếp đổi màu cảnh báo (dùng ở K-05). Mặc định 15 phút, khớp giá trị đang nhắc ở docs/nghiep-vu.md.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("branches", |table| {
            table.integer("kitchen_alert_minutes").default(15);
        })
        .await
}
