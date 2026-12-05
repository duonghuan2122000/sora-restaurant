//! Migration N-08: bảng `branches` — chi nhánh và cấu hình vận hành.
//! `code` là dạng thô duy nhất ở đây; B-03 sẽ validate dạng an toàn cho URL.
//! `opening_hours`/`holidays` lưu JSON tự do; cấu trúc nội dung do B-05 quy định.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branches", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("address").nullable();
            table.string("phone").nullable();
            table.json("opening_hours").nullable();
            table.json("holidays").nullable();
            table.boolean("ordering_enabled").default(true);
            table.boolean("auto_confirm").default(false);
            table
                .enumeration("status", ["active", "paused", "closed"])
                .default("active");
            table.timestamps();
        })
        .await
}
