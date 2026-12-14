//! S-12: sơ đồ bàn theo khu vực — trạng thái, thời gian ngồi, tổng món. Quyền + chi nhánh kiểm ở `routes/web.rs`.
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::middleware::branches::BranchParam;

#[derive(Serialize)]
pub struct MapTable {
    id: i64,
    name: String,
    seats: i64,
    /// `empty` | `occupied` | `pending_confirm` | `calling` (ưu tiên: calling > pending_confirm > occupied).
    status: &'static str,
    session_id: Option<i64>,
    opened_at: Option<String>,
    seated_minutes: Option<i64>,
    /// Tổng số lượng món chưa hủy của phiên đang mở.
    items_count: i64,
}

#[derive(Serialize)]
pub struct MapArea {
    id: i64,
    name: String,
    tables: Vec<MapTable>,
}

/// GET /branches/{branch}/table-map — khu vực theo `sort`, bàn đang bật theo tên; khu vực chưa có bàn vẫn trả về.
pub async fn index(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<Vec<MapArea>>> {
    let rows = db::query!(
        "SELECT a.id AS area_id, a.name AS area_name, t.id AS table_id, t.name, t.seats, \
         s.id AS session_id, CAST(s.opened_at AS CHAR) AS opened_at, \
         TIMESTAMPDIFF(MINUTE, s.opened_at, NOW()) AS seated_minutes, \
         CAST(COALESCE((SELECT SUM(i.qty) FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
           WHERE b.session_id = s.id AND i.status <> 'cancelled'), 0) AS SIGNED) AS items_count, \
         (SELECT COUNT(*) FROM order_batches b WHERE b.session_id = s.id AND b.status = 'pending') AS pending_batches, \
         (SELECT COUNT(*) FROM service_requests r WHERE r.session_id = s.id AND r.status = 'pending') AS calls \
         FROM areas a LEFT JOIN tables t ON t.area_id = a.id AND t.active = 1 \
         LEFT JOIN table_sessions s ON s.status = 'open' AND (s.table_id = t.id \
           OR EXISTS (SELECT 1 FROM session_tables st WHERE st.session_id = s.id AND st.table_id = t.id)) \
         WHERE a.branch_id = {branch} ORDER BY a.sort, a.id, t.name_key, t.id"
    )
    .select()
    .await?;

    let mut out: Vec<MapArea> = Vec::new();
    for r in &rows {
        let area_id: i64 = r.try_get("area_id")?;
        if out.last().is_none_or(|a| a.id != area_id) {
            out.push(MapArea {
                id: area_id,
                name: r.try_get("area_name")?,
                tables: Vec::new(),
            });
        }
        let Some(id) = r.try_get::<Option<i64>>("table_id")? else {
            continue;
        };
        let session_id: Option<i64> = r.try_get("session_id")?;
        let status = match session_id {
            None => "empty",
            _ if r.try_get::<i64>("calls")? > 0 => "calling",
            _ if r.try_get::<i64>("pending_batches")? > 0 => "pending_confirm",
            _ => "occupied",
        };
        out.last_mut().expect("vừa thêm").tables.push(MapTable {
            id,
            name: r.try_get("name")?,
            seats: r.try_get("seats")?,
            status,
            session_id,
            opened_at: r.try_get("opened_at")?,
            seated_minutes: r.try_get("seated_minutes")?,
            items_count: r.try_get("items_count")?,
        });
    }
    Ok(Json(out))
}
