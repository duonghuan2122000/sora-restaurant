//! Migration P-01: thêm `approval_status` vào `menu_items` — nền cho quy trình duyệt món riêng
//! chi nhánh (Manager đề xuất, Owner duyệt). Mặc định `approved` để không ảnh hưởng món hiện có
//! (món chung và món riêng đã bán trước khi có quy trình duyệt); món riêng tạo mới sau này khởi
//! tạo `draft` ở tầng ứng dụng (P-02), không phải mặc định cột.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.string("approval_status").default("approved");
        })
        .await
}
