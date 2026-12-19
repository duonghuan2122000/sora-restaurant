//! Menu hiệu lực của một chi nhánh (E-10): món chung + món riêng chi nhánh, áp ghi đè giá/bật tắt/hết món.
//! Chưa lọc theo khung giờ (`time_from/time_to`) — để tầng khách (F) lọc theo giờ hiện tại.
use laravel::db;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EffectiveItem {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    /// `COALESCE(override.price, price)`.
    pub price: i64,
    pub compare_price: Option<i64>,
    /// Đường dẫn ảnh món (C-08), `None` = không có ảnh.
    pub image_url: Option<String>,
    pub station: String,
    /// Hết món: trạng thái chung `sold_out` hoặc ghi đè `sold_out` của chi nhánh.
    pub sold_out: bool,
    /// Khung giờ bán `HH:MM` hiệu lực (E-09: riêng chi nhánh nếu có, không thì món chung); `None` là cả ngày.
    pub window: Option<(String, String)>,
}

/// Món bán được của chi nhánh, theo thứ tự danh mục rồi món. Bỏ món xóa mềm, ẩn (`hidden`),
/// tắt bán tại chi nhánh (`enabled = 0`), danh mục ẩn/xóa, món riêng của chi nhánh khác
/// và món riêng chưa được duyệt (P-02).
pub async fn for_branch(branch_id: i64) -> laravel::Result<Vec<EffectiveItem>> {
    let rows = db::query!(
        "SELECT m.id, m.category_id, m.name, COALESCE(o.price, m.price) AS price, m.compare_price, m.image_url, \
         m.station, (m.status = 'sold_out' OR COALESCE(o.sold_out, 0) = 1) AS sold_out, \
         COALESCE(o.time_from, m.time_from) AS time_from, COALESCE(o.time_to, m.time_to) AS time_to \
         FROM menu_items m JOIN categories c ON c.id = m.category_id \
         LEFT JOIN branch_item_overrides o ON o.item_id = m.id AND o.branch_id = {branch_id} \
         WHERE m.deleted_at IS NULL AND c.deleted_at IS NULL AND c.visible = 1 \
         AND (m.branch_id IS NULL OR (m.branch_id = {branch_id} AND m.approval_status = 'approved')) \
         AND m.status <> 'hidden' AND COALESCE(o.enabled, 1) = 1 \
         ORDER BY c.sort, c.id, m.sort, m.id"
    )
    .select()
    .await?;
    rows.iter()
        .map(|r| {
            Ok(EffectiveItem {
                id: r.try_get("id")?,
                category_id: r.try_get("category_id")?,
                name: r.try_get("name")?,
                price: r.try_get("price")?,
                compare_price: r.try_get("compare_price")?,
                image_url: r.try_get("image_url")?,
                station: r.try_get("station")?,
                sold_out: r.try_get::<i64>("sold_out")? != 0,
                window: r
                    .try_get::<Option<String>>("time_from")?
                    .zip(r.try_get::<Option<String>>("time_to")?),
            })
        })
        .collect()
}
