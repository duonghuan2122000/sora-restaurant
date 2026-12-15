//! K-01: món cần làm (`cooking`) theo trạm cho màn bếp. Vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::http::handlers::users::STATIONS;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

#[laravel::query]
pub struct StationQuery {
    station: Option<String>,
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

/// GET /branches/{branch}/kitchen/items — món `cooking` của phiên đang mở, đúng trạm, cũ nhất trước.
/// Kitchen: trạm lấy từ `user_branches` (bỏ qua `?station`). Owner/Manager: bắt buộc `?station=`.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Query(q): Query<StationQuery>,
) -> laravel::Result<Json<Vec<KitchenItem>>> {
    let station = if user.role == "kitchen" {
        match db::query!("SELECT station FROM user_branches WHERE user_id = {user.id} AND branch_id = {branch}")
            .select_one()
            .await?
        {
            Some(r) => r.try_get::<Option<String>>("station")?,
            None => None,
        }
    } else {
        q.station
    };
    let Some(station) = station.filter(|s| STATIONS.contains(&s.as_str())) else {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("station", "Thiếu hoặc sai trạm."),
        ));
    };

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
