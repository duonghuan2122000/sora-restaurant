//! Menu hiệu lực của một chi nhánh (E-10): món chung + món riêng chi nhánh, áp ghi đè giá/bật tắt/hết món.
//! Chưa lọc theo khung giờ (`time_from/time_to`) — để tầng khách (F) lọc theo giờ hiện tại.
use std::collections::HashMap;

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
    /// Nhóm tùy chọn gắn với món (C-11), theo thứ tự gắn.
    #[serde(default)]
    pub option_groups: Vec<OptionGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OptionGroup {
    pub id: i64,
    pub name: String,
    pub min_select: i64,
    pub max_select: i64,
    pub options: Vec<MenuOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MenuOption {
    pub id: i64,
    pub name: String,
    pub price_delta: i64,
    /// Hết chung hoặc hết tại chi nhánh (E-07).
    pub sold_out: bool,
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
    let mut groups = option_groups(branch_id).await?;
    rows.iter()
        .map(|r| {
            Ok(EffectiveItem {
                option_groups: groups.remove(&r.try_get::<i64>("id")?).unwrap_or_default(),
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

async fn option_groups(branch_id: i64) -> laravel::Result<HashMap<i64, Vec<OptionGroup>>> {
    let rows = db::query!(
        "SELECT i.item_id, g.id AS group_id, g.name AS group_name, g.min_select, g.max_select, o.id, o.name, \
         o.price_delta, (o.sold_out = 1 OR COALESCE(b.sold_out, 0) = 1) AS sold_out \
         FROM item_option_groups i JOIN option_groups g ON g.id = i.group_id AND g.deleted_at IS NULL \
         JOIN options o ON o.group_id = g.id AND o.deleted_at IS NULL \
         LEFT JOIN branch_option_overrides b ON b.option_id = o.id AND b.branch_id = {branch_id} \
         ORDER BY i.item_id, i.sort, g.id, o.sort, o.id"
    )
    .select()
    .await?;
    let mut out: HashMap<i64, Vec<OptionGroup>> = HashMap::new();
    for r in &rows {
        let groups = out.entry(r.try_get("item_id")?).or_default();
        let id: i64 = r.try_get("group_id")?;
        if groups.last().is_none_or(|g| g.id != id) {
            groups.push(OptionGroup {
                id,
                name: r.try_get("group_name")?,
                min_select: r.try_get("min_select")?,
                max_select: r.try_get("max_select")?,
                options: Vec::new(),
            });
        }
        if let Some(group) = groups.last_mut() {
            group.options.push(MenuOption {
                id: r.try_get("id")?,
                name: r.try_get("name")?,
                price_delta: r.try_get("price_delta")?,
                sold_out: r.try_get::<i64>("sold_out")? != 0,
            });
        }
    }
    Ok(out)
}
