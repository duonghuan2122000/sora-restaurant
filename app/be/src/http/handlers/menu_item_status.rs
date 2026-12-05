//! Đổi trạng thái món của menu chung (C-05): Đang bán / Tạm hết / Ẩn. Tách khỏi PUT để nhân viên không cần gửi cả món.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::handlers::menu_items::{self, Item};
use crate::models::User;
use crate::services::menu_items as rules;

/// PATCH /menu/items/{id}/status — body `{ "status": "on_sale" | "sold_out" | "hidden" }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Item>> {
    let before = menu_items::find(id).await?;
    let status = match body.get("status").and_then(Value::as_str) {
        Some(s) if rules::STATUSES.contains(&s) => s.to_owned(),
        _ => {
            return Err(laravel::Error::new(
                422,
                InvalidInput::new().with("status", "Trạng thái không hợp lệ."),
            ));
        }
    };

    db::query!("UPDATE menu_items SET status = {status}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;

    let after = menu_items::find(id).await?;
    audit::record(
        AuditEntry::new("menu_item.status", "menu_item")
            .user(user.id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}
