//! Migration E-07: bảng `branch_option_overrides` — hết tùy chọn (vd. trân châu) theo chi nhánh.
//! Một dòng cho mỗi cặp (chi nhánh, tùy chọn); `sold_out = true` là hết tại chi nhánh đó.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branch_option_overrides", |table| {
            table.id();
            table.foreign_id("branch_id").constrained().cascade_on_delete();
            table.foreign_id("option_id").references("options");
            table.boolean("sold_out").default(false);
            table.timestamps();
            table.unique(["branch_id", "option_id"]);
        })
        .await
}
