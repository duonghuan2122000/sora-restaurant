//! Giờ mở cửa theo thứ + ngày nghỉ của chi nhánh (B-06): Owner và Manager xem, chỉ Owner sửa.
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::branch_hours as rules;
use crate::services::opening_hours::{BranchSchedule, status};
use laravel::auth::Authenticated;

struct Stored {
    status: String,
    opening_hours: Option<Value>,
    holidays: Option<Value>,
}

async fn load(id: i64) -> laravel::Result<Stored> {
    let row = db::query!("SELECT status, opening_hours, holidays FROM branches WHERE id = {id}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::not_found("Không tìm thấy chi nhánh."));
    };
    Ok(Stored {
        status: row.try_get("status")?,
        opening_hours: row.try_get("opening_hours")?,
        holidays: row.try_get("holidays")?,
    })
}

fn view(stored: &Stored) -> Value {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default();
    let schedule = BranchSchedule {
        status: &stored.status,
        opening_hours: stored.opening_hours.as_ref(),
        holidays: stored.holidays.as_ref(),
    };
    let state = status(&schedule, now);
    let holidays = stored
        .holidays
        .clone()
        .filter(Value::is_array)
        .unwrap_or_else(|| json!([]));
    json!({
        "opening_hours": stored.opening_hours,
        "holidays": holidays,
        "open": state.open,
        "next_open": state.next_open.map(|n| json!({
            "at": n.at, "date": n.date, "time": n.time, "weekday": n.weekday,
        })),
    })
}

/// GET /branches/{branch}/hours — quyền chi nhánh đã kiểm bởi `require_branch`.
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(view(&load(id).await?)))
}

/// PUT /branches/{branch}/hours — Owner thay `opening_hours` (null = mở cả ngày) và `holidays`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Value>> {
    let before = load(id).await?;
    let hours = rules::clean_opening_hours(body.get("opening_hours"));
    let holidays = rules::clean_holidays(body.get("holidays"));

    let mut errors = InvalidInput::new();
    if let Err(list) = &hours {
        for (field, message) in list {
            errors = errors.with(field, *message);
        }
    }
    if let Err(message) = &holidays {
        errors = errors.with("holidays", *message);
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }
    let hours = hours.unwrap_or_default();
    let holidays = json!(holidays.unwrap_or_default());
    let hours_text = hours.as_ref().map(Value::to_string);
    let holidays_text = holidays.to_string();

    db::query!(
        "UPDATE branches SET opening_hours = {hours_text}, holidays = {holidays_text}, updated_at = NOW() \
         WHERE id = {id}"
    )
    .update()
    .await?;

    let after = load(id).await?;
    audit::record(
        AuditEntry::new("branch.hours.update", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .before(json!({"opening_hours": before.opening_hours, "holidays": before.holidays}))
            .after(json!({"opening_hours": after.opening_hours, "holidays": after.holidays})),
    )
    .await?;
    Ok(Json(view(&after)))
}
