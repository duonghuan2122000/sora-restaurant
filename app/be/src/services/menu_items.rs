//! Món ăn của menu chung (C-03): hằng giá trị, đếm/tìm/xóa mềm. API quản lý món ở C-04/C-05.
use laravel::db;

pub const STATIONS: [&str; 3] = ["kitchen", "bar", "counter"];
pub const STATUSES: [&str; 3] = ["on_sale", "sold_out", "hidden"];
pub const LABELS: [&str; 5] = ["new", "best", "spicy", "veg", "special"];

/// Món lưu trong bảng `menu_items` (tiền là số nguyên VNĐ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub price: i64,
    pub compare_price: Option<i64>,
    pub station: String,
    pub status: String,
}

/// Số món chưa xóa (mọi trạng thái) của một danh mục.
pub async fn count_in_category(category_id: i64) -> laravel::Result<i64> {
    Ok(
        db::query!("SELECT COUNT(*) FROM menu_items WHERE category_id = {category_id} AND deleted_at IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
    )
}

/// Tìm món chưa xóa theo mã.
pub async fn find(id: i64) -> laravel::Result<Option<MenuItem>> {
    let row = db::query!(
        "SELECT id, category_id, name, price, compare_price, station, status FROM menu_items \
         WHERE id = {id} AND deleted_at IS NULL"
    )
    .select_one()
    .await?;
    row.map(|row| {
        Ok(MenuItem {
            id: row.try_get("id")?,
            category_id: row.try_get("category_id")?,
            name: row.try_get("name")?,
            price: row.try_get("price")?,
            compare_price: row.try_get("compare_price")?,
            station: row.try_get("station")?,
            status: row.try_get("status")?,
        })
    })
    .transpose()
}

/// Có món chưa xóa nào khác (trừ `except_id`) trong danh mục trùng tên (không phân biệt hoa thường) không.
pub async fn name_taken(category_id: i64, name: &str, except_id: Option<i64>) -> laravel::Result<bool> {
    let key = name.trim().to_lowercase();
    let except = except_id.unwrap_or(0);
    let count = db::query!(
        "SELECT COUNT(*) FROM menu_items WHERE category_id = {category_id} AND name_key = {key} \
         AND deleted_at IS NULL AND id <> {except}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(count > 0)
}

/// Xóa mềm: giữ dữ liệu cho lịch sử đơn (BR-10). Trả true nếu có món bị xóa.
pub async fn soft_delete(id: i64) -> laravel::Result<bool> {
    let affected =
        db::query!("UPDATE menu_items SET deleted_at = CURRENT_TIMESTAMP WHERE id = {id} AND deleted_at IS NULL")
            .update()
            .await?;
    Ok(affected > 0)
}
