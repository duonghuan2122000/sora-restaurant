//! Hết tùy chọn theo chi nhánh (E-07). Owner, Manager, Staff, Kitchen đều được gọi;
//! quyền chi nhánh đã kiểm bởi `require_branch`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

#[derive(Serialize)]
pub struct OptionSoldOut {
    branch_id: i64,
    option_id: i64,
    sold_out: bool,
}

#[derive(Deserialize)]
pub struct OptionParam {
    option: i64,
}

/// GET /branches/{branch}/option-sold-out — các tùy chọn đang hết tại chi nhánh.
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<OptionSoldOut>>> {
    let branch = param.branch;
    let rows = db::query!(
        "SELECT option_id FROM branch_option_overrides WHERE branch_id = {branch} AND sold_out = 1 ORDER BY option_id"
    )
    .select()
    .await?;
    Ok(Json(
        rows.iter()
            .map(|row| {
                Ok(OptionSoldOut {
                    branch_id: branch,
                    option_id: row.try_get("option_id")?,
                    sold_out: true,
                })
            })
            .collect::<laravel::Result<_>>()?,
    ))
}

/// PUT /branches/{branch}/option-sold-out/{option} — body `{ "sold_out": true|false }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(option_param): Params<OptionParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OptionSoldOut>> {
    let (branch, option) = (branch_param.branch, option_param.option);
    let Some(sold_out) = body.get("sold_out").and_then(Value::as_bool) else {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("sold_out", "Trạng thái hết phải là true hoặc false."),
        ));
    };
    let exists = db::query!("SELECT COUNT(*) FROM options WHERE id = {option} AND deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if exists == 0 {
        return Err(ApiError::not_found("Không tìm thấy tùy chọn."));
    }
    let before =
        db::query!("SELECT sold_out FROM branch_option_overrides WHERE branch_id = {branch} AND option_id = {option}")
            .scalar::<bool>()
            .await?;

    if before.is_some() {
        db::query!(
            "UPDATE branch_option_overrides SET sold_out = {sold_out}, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND option_id = {option}"
        )
        .update()
        .await?;
    } else {
        db::query!(
            "INSERT INTO branch_option_overrides (branch_id, option_id, sold_out, created_at, updated_at) \
             VALUES ({branch}, {option}, {sold_out}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }

    audit::record(
        AuditEntry::new("branch_option.sold_out", "option")
            .user(user.id)
            .branch(branch)
            .entity_id(option)
            .before(json!({ "sold_out": before.unwrap_or(false) }))
            .after(json!({ "sold_out": sold_out })),
    )
    .await?;
    Ok(Json(OptionSoldOut {
        branch_id: branch,
        option_id: option,
        sold_out,
    }))
}
