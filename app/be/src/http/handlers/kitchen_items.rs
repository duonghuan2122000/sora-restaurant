//! K-01/K-03: món cần làm (`cooking`) theo trạm cho màn bếp. Vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::events::{OrderItemStatusChanged, ReadyItemsChanged};
use crate::http::error::ApiError;
use crate::http::handlers::users::STATIONS;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

#[laravel::query]
pub struct StationQuery {
    station: Option<String>,
}

/// K-05: chỉ ngưỡng cảnh báo bếp cho màn KDS — không trả các cấu hình khác của B-07.
#[derive(Serialize)]
pub struct KitchenSettings {
    kitchen_alert_minutes: i64,
}

#[derive(Serialize)]
pub struct KitchenItem {
    id: i64,
    batch_id: i64,
    session_id: i64,
    table_name: String,
    name: String,
    qty: i64,
    note: Option<String>,
    options: Option<serde_json::Value>,
    batch_note: Option<String>,
    cooking_at: Option<String>,
}

/// Trạm thao tác: Kitchen lấy từ `user_branches`; Owner/Manager truyền `?station=`. Thiếu/sai → 422.
async fn resolve_station(user: &User, branch: i64, q: Option<String>) -> laravel::Result<String> {
    let station = if user.role == "kitchen" {
        match db::query!("SELECT station FROM user_branches WHERE user_id = {user.id} AND branch_id = {branch}")
            .select_one()
            .await?
        {
            Some(r) => r.try_get::<Option<String>>("station")?,
            None => None,
        }
    } else {
        q
    };
    station
        .filter(|s| STATIONS.contains(&s.as_str()))
        .ok_or_else(|| laravel::Error::new(422, InvalidInput::new().with("station", "Thiếu hoặc sai trạm.")))
}

/// GET /branches/{branch}/kitchen/settings — ngưỡng cảnh báo bếp (K-05); vai trò + chi nhánh đã kiểm ở route.
pub async fn settings(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<KitchenSettings>> {
    let row = db::query!("SELECT kitchen_alert_minutes FROM branches WHERE id = {branch}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::not_found("Không tìm thấy chi nhánh."));
    };
    Ok(Json(KitchenSettings {
        kitchen_alert_minutes: row.try_get("kitchen_alert_minutes")?,
    }))
}

/// GET /branches/{branch}/kitchen/items — món `cooking` của phiên đang mở, đúng trạm, cũ nhất trước.
/// Kitchen: trạm lấy từ `user_branches` (bỏ qua `?station`). Owner/Manager: bắt buộc `?station=`.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Query(q): Query<StationQuery>,
) -> laravel::Result<Json<Vec<KitchenItem>>> {
    let station = resolve_station(&user, branch, q.station).await?;

    let rows = db::query!(
        "SELECT i.id, i.batch_id, b.session_id, t.name AS table_name, i.item_name_snapshot, i.qty, i.note, \
         i.options_snapshot, b.note AS batch_note, CAST(i.cooking_at AS CHAR) AS cooking_at \
         FROM order_items i \
         JOIN order_batches b ON b.id = i.batch_id \
         JOIN table_sessions s ON s.id = b.session_id \
         JOIN tables t ON t.id = s.table_id \
         JOIN menu_items m ON m.id = i.item_id \
         WHERE s.branch_id = {branch} AND s.status = 'open' AND i.status = 'cooking' AND m.station = {station} \
         ORDER BY i.cooking_at, i.id"
    )
    .select()
    .await?;

    let items = rows
        .iter()
        .map(|r| {
            Ok(KitchenItem {
                id: r.try_get("id")?,
                batch_id: r.try_get("batch_id")?,
                session_id: r.try_get("session_id")?,
                table_name: r.try_get("table_name")?,
                name: r.try_get("item_name_snapshot")?,
                qty: r.try_get("qty")?,
                note: r.try_get("note")?,
                options: r.try_get("options_snapshot")?,
                batch_note: r.try_get("batch_note")?,
                cooking_at: r.try_get("cooking_at")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(Json(items))
}

#[derive(Deserialize)]
pub struct IdParam {
    id: i64,
}

#[derive(Serialize)]
pub struct Moved {
    ids: Vec<i64>,
    status: &'static str,
}

/// Chuyển `from` → `to` (`cooking`↔`ready`) cho từng món; khóa dòng, kiểm chi nhánh/trạm/phiên mở. Một món lỗi → rollback tất cả.
async fn move_items(branch: i64, station: &str, ids: &[i64], to_ready: bool) -> laravel::Result<()> {
    let (from, code, msg) = if to_ready {
        ("cooking", "item_not_cooking", "Món không ở trạng thái Đang làm.")
    } else {
        ("ready", "item_not_ready", "Món không ở trạng thái Sẵn sàng.")
    };
    let moved = db::transaction(async |_tx| {
        let mut moved = Vec::with_capacity(ids.len());
        for &id in ids {
            let row = db::query!(
                "SELECT i.status, i.batch_id, s.status AS session_status, s.token AS session_token, m.station \
                 FROM order_items i \
                 JOIN order_batches b ON b.id = i.batch_id \
                 JOIN table_sessions s ON s.id = b.session_id \
                 JOIN menu_items m ON m.id = i.item_id \
                 WHERE i.id = {id} AND s.branch_id = {branch} FOR UPDATE"
            )
            .select_one()
            .await?;
            let Some(row) = row.filter(|r| r.try_get::<String>("station").is_ok_and(|s| s == station)) else {
                return laravel::Result::Err(ApiError::not_found("Không tìm thấy món."));
            };
            if row.try_get::<String>("status")? != from {
                return Err(ApiError::abort(409, code, msg));
            }
            if row.try_get::<String>("session_status")? != "open" {
                return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
            }
            if to_ready {
                db::query!(
                    "UPDATE order_items SET status = 'ready', ready_at = NOW(), updated_at = NOW() WHERE id = {id}"
                )
                .update()
                .await?;
            } else {
                db::query!(
                    "UPDATE order_items SET status = 'cooking', ready_at = NULL, updated_at = NOW() WHERE id = {id}"
                )
                .update()
                .await?;
            }
            moved.push((
                id,
                row.try_get::<i64>("batch_id")?,
                row.try_get::<String>("session_token")?,
            ));
        }
        laravel::Result::Ok(moved)
    })
    .await?;
    // RT-11: một sự kiện cho cả thao tác; lỗi phát không làm hỏng thao tác đã lưu.
    if let Err(error) = (ReadyItemsChanged { branch_id: branch }).dispatch().await {
        laravel::report(error);
    }
    let status = if to_ready { "ready" } else { "cooking" };
    for (item_id, batch_id, session_token) in moved {
        OrderItemStatusChanged::new(session_token, item_id, batch_id, status, None)
            .dispatch()
            .await?;
    }
    Ok(())
}

/// POST /branches/{branch}/kitchen/items/{id}/ready — một món Đang làm → Sẵn sàng. 404 | 409 `item_not_cooking` | `session_closed` | 422 station.
pub async fn ready(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(IdParam { id }): Params<IdParam>,
    Query(q): Query<StationQuery>,
) -> laravel::Result<Json<Moved>> {
    let station = resolve_station(&user, branch, q.station).await?;
    move_items(branch, &station, &[id], true).await?;
    Ok(Json(Moved {
        ids: vec![id],
        status: "ready",
    }))
}

/// POST /branches/{branch}/kitchen/batches/{id}/ready — mọi món Đang làm của trạm trong lượt gọi → Sẵn sàng.
/// 404 (lượt không thuộc chi nhánh) | 409 `no_cooking_items` | `session_closed`.
pub async fn batch_ready(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(IdParam { id }): Params<IdParam>,
    Query(q): Query<StationQuery>,
) -> laravel::Result<Json<Moved>> {
    let station = resolve_station(&user, branch, q.station).await?;
    let exists = db::query!(
        "SELECT b.id FROM order_batches b JOIN table_sessions s ON s.id = b.session_id \
         WHERE b.id = {id} AND s.branch_id = {branch}"
    )
    .select_one()
    .await?;
    if exists.is_none() {
        return Err(ApiError::not_found("Không tìm thấy lượt gọi."));
    }
    let rows = db::query!(
        "SELECT i.id FROM order_items i JOIN menu_items m ON m.id = i.item_id \
         WHERE i.batch_id = {id} AND i.status = 'cooking' AND m.station = {station} ORDER BY i.id"
    )
    .select()
    .await?;
    let ids = rows
        .iter()
        .map(|r| r.try_get("id"))
        .collect::<laravel::Result<Vec<i64>>>()?;
    if ids.is_empty() {
        return Err(ApiError::abort(
            409,
            "no_cooking_items",
            "Không còn món Đang làm của trạm trong lượt này.",
        ));
    }
    move_items(branch, &station, &ids, true).await?;
    Ok(Json(Moved { ids, status: "ready" }))
}

/// POST /branches/{branch}/kitchen/items/undo — body `{"ids":[N,...]}` (1–100): hoàn tác Sẵn sàng → Đang làm.
/// 404 | 409 `item_not_ready` (đã phục vụ/đã hoàn tác) | `session_closed` | 422 `ids`/station. Không giới hạn thời gian ở BE (10 giây là việc của FE).
pub async fn undo(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Query(q): Query<StationQuery>,
    Json(body): Json<serde_json::Value>,
) -> laravel::Result<Json<Moved>> {
    let station = resolve_station(&user, branch, q.station).await?;
    let ids: Option<Vec<i64>> = body
        .get("ids")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().map(|v| v.as_i64()).collect::<Option<_>>())
        .unwrap_or(None);
    let Some(ids) = ids.filter(|v| (1..=100).contains(&v.len())) else {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("ids", "Danh sách món không hợp lệ."),
        ));
    };
    move_items(branch, &station, &ids, false).await?;
    Ok(Json(Moved { ids, status: "cooking" }))
}
