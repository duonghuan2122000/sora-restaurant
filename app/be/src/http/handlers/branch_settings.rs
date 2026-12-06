//! Cấu hình vận hành chi nhánh (B-07): cho khách tự gọi món, tự động xác nhận đơn, ngưỡng cảnh
//! báo bếp. Owner xem + sửa; Manager chỉ xem (chi nhánh được giao, kiểm bởi `require_branch`).
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::branches as rules;

#[derive(Serialize, Clone)]
pub struct Settings {
    ordering_enabled: bool,
    auto_confirm: bool,
    kitchen_alert_minutes: i64,
}

async fn load(id: i64) -> laravel::Result<Settings> {
    let row = db::query!("SELECT ordering_enabled, auto_confirm, kitchen_alert_minutes FROM branches WHERE id = {id}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::not_found("Không tìm thấy chi nhánh."));
    };
    Ok(Settings {
        ordering_enabled: row.try_get("ordering_enabled")?,
        auto_confirm: row.try_get("auto_confirm")?,
        kitchen_alert_minutes: row.try_get("kitchen_alert_minutes")?,
    })
}

fn bool_field(body: &Value, key: &str, label: &str) -> Result<bool, &'static str> {
    match body.get(key) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => {
            let _ = label;
            Err("Giá trị phải là true/false.")
        }
    }
}

/// GET /branches/{branch}/settings — quyền chi nhánh đã kiểm bởi `require_branch`.
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Settings>> {
    Ok(Json(load(id).await?))
}

/// PUT /branches/{branch}/settings — Owner thay cả 3 trường cùng lúc (yêu cầu đủ cả 3).
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Settings>> {
    let before = load(id).await?;

    let ordering_enabled = bool_field(&body, "ordering_enabled", "Cho khách tự gọi món");
    let auto_confirm = bool_field(&body, "auto_confirm", "Tự động xác nhận đơn");
    let kitchen_alert_minutes = match body.get("kitchen_alert_minutes") {
        Some(v) => rules::clean_kitchen_alert_minutes(v),
        None => Err("Ngưỡng cảnh báo bếp là bắt buộc."),
    };

    let mut errors = InvalidInput::new();
    if let Err(m) = &ordering_enabled {
        errors = errors.with("ordering_enabled", *m);
    }
    if let Err(m) = &auto_confirm {
        errors = errors.with("auto_confirm", *m);
    }
    if let Err(m) = &kitchen_alert_minutes {
        errors = errors.with("kitchen_alert_minutes", *m);
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }
    let ordering_enabled = ordering_enabled.unwrap();
    let auto_confirm = auto_confirm.unwrap();
    let kitchen_alert_minutes = kitchen_alert_minutes.unwrap();

    db::query!(
        "UPDATE branches SET ordering_enabled = {ordering_enabled}, auto_confirm = {auto_confirm}, \
         kitchen_alert_minutes = {kitchen_alert_minutes}, updated_at = NOW() WHERE id = {id}"
    )
    .update()
    .await?;

    let after = load(id).await?;
    audit::record(
        AuditEntry::new("branch.settings.update", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}
