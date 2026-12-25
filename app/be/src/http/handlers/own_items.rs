//! Món riêng chi nhánh (P-02): tạo/sửa ở trạng thái Nháp và gửi Owner duyệt. Owner duyệt/từ chối (P-04).
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::events::{notify_own_item_decided, notify_own_item_pending};
use crate::http::error::ApiError;
use crate::http::handlers::menu_items::{Item, from_row, merge};
use crate::models::User;
use crate::services::menu_items as rules;

#[derive(Serialize)]
pub struct OwnItem {
    #[serde(flatten)]
    item: Item,
    approval_status: String,
    /// Lý do của lần gửi duyệt/sửa gần nhất, chỉ có khi lần đó bị từ chối.
    reject_reason: Option<String>,
    /// Món đã duyệt đang có một đề xuất sửa (P-07) chờ Owner quyết định; bản khách thấy chưa đổi.
    edit_pending: bool,
}

#[derive(Deserialize)]
pub struct BranchParam {
    branch: i64,
}

#[derive(Deserialize)]
pub struct ItemParam {
    id: i64,
}

/// Món riêng chưa xóa của chi nhánh; `id = None` là tất cả.
async fn load(branch: i64, id: Option<i64>) -> laravel::Result<Vec<OwnItem>> {
    let rows = db::query!(
        "SELECT m.id, m.category_id, m.name, m.price, m.compare_price, m.description, m.image_url, m.labels, \
         m.station, m.status, m.time_from, m.time_to, m.sort, m.approval_status, \
         (SELECT a.decision FROM item_approvals a WHERE a.item_id = m.id ORDER BY a.id DESC LIMIT 1) \
         AS latest_decision, \
         (SELECT a.reject_reason FROM item_approvals a WHERE a.item_id = m.id ORDER BY a.id DESC LIMIT 1) \
         AS reject_reason \
         FROM menu_items m WHERE m.branch_id = {branch} AND m.deleted_at IS NULL \
         AND ({id} IS NULL OR m.id = {id}) ORDER BY m.category_id, m.sort, m.id"
    )
    .select()
    .await?;
    rows.iter()
        .map(|row| {
            let approval_status: String = row.try_get("approval_status")?;
            let latest_decision: Option<String> = row.try_get("latest_decision")?;
            let reason: Option<String> = row.try_get("reject_reason")?;
            Ok(OwnItem {
                item: from_row(row)?,
                reject_reason: reason.filter(|_| latest_decision.as_deref() == Some("rejected")),
                edit_pending: approval_status == "approved" && latest_decision.is_none(),
                approval_status,
            })
        })
        .collect()
}

async fn find(branch: i64, id: i64) -> laravel::Result<OwnItem> {
    load(branch, Some(id))
        .await?
        .pop()
        .ok_or_else(|| ApiError::not_found("Không tìm thấy món."))
}

/// Khóa dòng món (trong transaction) rồi đọc trạng thái hiện tại.
async fn lock(branch: i64, id: i64) -> laravel::Result<OwnItem> {
    db::query!("SELECT id FROM menu_items WHERE id = {id} AND branch_id = {branch} FOR UPDATE")
        .select_one()
        .await?;
    find(branch, id).await
}

/// Như `lock`, chỉ cho đi tiếp khi còn Nháp hoặc Từ chối.
async fn lock_editable(branch: i64, id: i64) -> laravel::Result<OwnItem> {
    let own = lock(branch, id).await?;
    if !matches!(own.approval_status.as_str(), "draft" | "rejected") {
        return Err(ApiError::abort(
            409,
            "item_not_editable",
            "Chỉ sửa hoặc gửi duyệt được món Nháp hoặc bị Từ chối.",
        ));
    }
    Ok(own)
}

async fn log(action: &str, user: i64, branch: i64, before: Option<Value>, after: &OwnItem) -> laravel::Result<()> {
    let mut entry = AuditEntry::new(action, "menu_item")
        .user(user)
        .branch(branch)
        .entity_id(after.item.id)
        .after(json!(after));
    if let Some(before) = before {
        entry = entry.before(before);
    }
    audit::record(entry).await
}

/// GET /branches/{branch}/own-items
pub async fn index(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<Vec<OwnItem>>> {
    Ok(Json(load(branch, None).await?))
}

/// POST /branches/{branch}/own-items — luôn tạo ở trạng thái Nháp.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<OwnItem>)> {
    let d = merge(&body, None, Some(branch)).await?;
    let key = d.name.to_lowercase();
    let labels = d.labels.join(",");
    let sort = rules::next_sort(d.category_id).await?;
    let (from, to) = d.window.clone().unzip();

    let created = db::transaction(async |_tx| {
        db::query!(
            "INSERT INTO menu_items (branch_id, approval_status, category_id, name, name_key, price, compare_price, \
             description, image_url, labels, station, status, time_from, time_to, sort) VALUES ({branch}, 'draft', \
             {d.category_id}, {d.name}, {key}, {d.price}, {d.compare_price}, {d.description}, {d.image_url}, \
             {labels}, {d.station}, {d.status}, {from}, {to}, {sort})"
        )
        .insert()
        .await?;
        let id = db::query!("SELECT MAX(id) FROM menu_items WHERE branch_id = {branch} AND name_key = {key}")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        let created = find(branch, id).await?;
        log("own_item.create", user.id, branch, None, &created).await?;
        laravel::Result::Ok(created)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /branches/{branch}/own-items/{id} — Nháp/Từ chối: sửa trực tiếp, giữ nguyên trạng thái duyệt.
/// Đã duyệt (P-07): không ghi đè bản khách đang thấy — lưu thành đề xuất, chờ Owner duyệt lại
/// (trạng thái món vẫn giữ nguyên qua `PATCH .../status`, không cần duyệt).
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OwnItem>> {
    let (after, proposed_edit) = db::transaction(async |_tx| {
        let before = lock(branch, id).await?;
        if before.approval_status == "approved" {
            if before.edit_pending {
                return Err(ApiError::abort(
                    409,
                    "edit_pending",
                    "Đang có một đề xuất sửa chờ Owner duyệt, không gửi thêm được.",
                ));
            }
            let d = merge(&body, Some(&before.item), Some(branch)).await?;
            let (from, to) = d.window.clone().unzip();
            let proposed = json!({
                "category_id": d.category_id,
                "name": d.name,
                "price": d.price,
                "compare_price": d.compare_price,
                "description": d.description,
                "image_url": d.image_url,
                "labels": d.labels,
                "station": d.station,
                "time_from": from,
                "time_to": to,
            })
            .to_string();
            db::query!(
                "INSERT INTO item_approvals (item_id, proposed, submitted_by, submitted_at, created_at, updated_at) \
                 VALUES ({id}, {proposed}, {user.id}, NOW(), NOW(), NOW())"
            )
            .insert()
            .await?;
            let after = find(branch, id).await?;
            log("own_item.propose_edit", user.id, branch, Some(json!(before)), &after).await?;
            return laravel::Result::Ok((after, true));
        }
        if !matches!(before.approval_status.as_str(), "draft" | "rejected") {
            return Err(ApiError::abort(
                409,
                "item_not_editable",
                "Chỉ sửa hoặc gửi duyệt được món Nháp hoặc bị Từ chối.",
            ));
        }
        let d = merge(&body, Some(&before.item), Some(branch)).await?;
        let key = d.name.to_lowercase();
        let labels = d.labels.join(",");
        let (from, to) = d.window.clone().unzip();
        // ponytail: đổi danh mục giữ nguyên `sort` (chưa có API sắp xếp món riêng).
        db::query!(
            "UPDATE menu_items SET category_id = {d.category_id}, name = {d.name}, name_key = {key}, \
             price = {d.price}, compare_price = {d.compare_price}, description = {d.description}, \
             image_url = {d.image_url}, labels = {labels}, station = {d.station}, status = {d.status}, \
             time_from = {from}, time_to = {to}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
        )
        .update()
        .await?;
        let after = find(branch, id).await?;
        log("own_item.update", user.id, branch, Some(json!(before)), &after).await?;
        laravel::Result::Ok((after, false))
    })
    .await?;
    if proposed_edit {
        let owners = db::query!("SELECT id FROM users WHERE role = 'owner'").select().await?;
        for row in &owners {
            let owner_id: i64 = row.try_get("id")?;
            notify_own_item_pending(owner_id, id, after.item.name.clone(), branch).await;
        }
    }
    Ok(Json(after))
}

/// PATCH /branches/{branch}/own-items/{id}/status — báo hết/mở bán lại (P-07): không cần duyệt,
/// kể cả khi món đang Đã duyệt hoặc có đề xuất sửa chờ duyệt.
pub async fn update_status(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OwnItem>> {
    let status = match body.get("status").and_then(Value::as_str) {
        Some(s) if rules::STATUSES.contains(&s) => s.to_owned(),
        _ => {
            return Err(laravel::Error::new(
                422,
                InvalidInput::new().with("status", "Trạng thái không hợp lệ."),
            ));
        }
    };
    let after = db::transaction(async |_tx| {
        let before = lock(branch, id).await?;
        db::query!("UPDATE menu_items SET status = {status}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
        let after = find(branch, id).await?;
        log("own_item.status", user.id, branch, Some(json!(before)), &after).await?;
        laravel::Result::Ok(after)
    })
    .await?;
    Ok(Json(after))
}

/// POST /branches/{branch}/own-items/{id}/submit — Nháp/Từ chối → Chờ duyệt.
pub async fn submit(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
) -> laravel::Result<Json<OwnItem>> {
    let after = db::transaction(async |_tx| {
        let before = lock_editable(branch, id).await?;
        // Kiểm lại toàn bộ: danh mục có thể đã xóa, tên có thể đã trùng món chung mới.
        merge(&json!({}), Some(&before.item), Some(branch)).await?;
        let proposed = json!(before.item).to_string();
        db::query!(
            "INSERT INTO item_approvals (item_id, proposed, submitted_by, submitted_at, created_at, updated_at) \
             VALUES ({id}, {proposed}, {user.id}, NOW(), NOW(), NOW())"
        )
        .insert()
        .await?;
        db::query!("UPDATE menu_items SET approval_status = 'pending', updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
        let after = find(branch, id).await?;
        log("own_item.submit", user.id, branch, Some(json!(before)), &after).await?;
        laravel::Result::Ok(after)
    })
    .await?;
    let owners = db::query!("SELECT id FROM users WHERE role = 'owner'").select().await?;
    for row in &owners {
        let owner_id: i64 = row.try_get("id")?;
        notify_own_item_pending(owner_id, id, after.item.name.clone(), branch).await;
    }
    Ok(Json(after))
}

const REASON_MAX: usize = 500;

/// Chờ duyệt → Đã duyệt (`reason = None`) hoặc Từ chối; ghi vào lần gửi duyệt mới nhất.
async fn decide(user: i64, branch: i64, id: i64, reason: Option<String>) -> laravel::Result<OwnItem> {
    let (status, action) = match reason {
        Some(_) => ("rejected", "own_item.reject"),
        None => ("approved", "own_item.approve"),
    };
    let after = db::transaction(async |_tx| {
        let before = lock(branch, id).await?;
        // P-07: món đã duyệt với một đề xuất sửa (`edit_pending`) — khác luồng Chờ duyệt thường,
        // vì bản khách thấy vẫn phải là bản cũ cho tới khi đề xuất này được duyệt.
        let edit_mode = before.approval_status == "approved" && before.edit_pending;
        if !edit_mode && before.approval_status != "pending" {
            return Err(ApiError::abort(
                409,
                "item_not_pending",
                "Chỉ duyệt hoặc từ chối được món đang Chờ duyệt.",
            ));
        }
        let submitted_by =
            db::query!("SELECT submitted_by FROM item_approvals WHERE item_id = {id} ORDER BY id DESC LIMIT 1")
                .scalar::<i64>()
                .await?
                .unwrap_or_default();
        if reason.is_none() {
            if edit_mode {
                // Áp đề xuất đã lưu vào bản hiển thị; kiểm lại toàn bộ vì menu chung có thể đã đổi.
                let proposed: String =
                    db::query!("SELECT proposed FROM item_approvals WHERE item_id = {id} ORDER BY id DESC LIMIT 1")
                        .scalar::<String>()
                        .await?
                        .unwrap_or_default();
                let body: Value = serde_json::from_str(&proposed).unwrap_or_default();
                let d = merge(&body, Some(&before.item), Some(branch)).await?;
                let key = d.name.to_lowercase();
                let labels = d.labels.join(",");
                let (from, to) = d.window.clone().unzip();
                db::query!(
                    "UPDATE menu_items SET category_id = {d.category_id}, name = {d.name}, name_key = {key}, \
                     price = {d.price}, compare_price = {d.compare_price}, description = {d.description}, \
                     image_url = {d.image_url}, labels = {labels}, station = {d.station}, \
                     time_from = {from}, time_to = {to}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
                )
                .update()
                .await?;
            } else {
                // Menu chung có thể đã đổi từ lúc gửi (vd. thêm món trùng tên).
                merge(&json!({}), Some(&before.item), Some(branch)).await?;
            }
        }
        db::query!(
            "UPDATE item_approvals SET decision = {status}, decided_by = {user}, decided_at = NOW(), \
             reject_reason = {reason}, updated_at = NOW() WHERE item_id = {id} ORDER BY id DESC LIMIT 1"
        )
        .update()
        .await?;
        if !edit_mode {
            db::query!(
                "UPDATE menu_items SET approval_status = {status}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
            )
            .update()
            .await?;
        }
        let after = find(branch, id).await?;
        log(action, user, branch, Some(json!(before)), &after).await?;
        laravel::Result::Ok((after, submitted_by))
    })
    .await?;
    let (after, submitted_by) = after;
    notify_own_item_decided(submitted_by, after.item.id, after.item.name.clone(), status, reason).await;
    Ok(after)
}

/// POST /branches/{branch}/own-items/{id}/approve — chỉ Owner.
pub async fn approve(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
) -> laravel::Result<Json<OwnItem>> {
    Ok(Json(decide(user.id, branch, id, None).await?))
}

/// POST /branches/{branch}/own-items/{id}/reject `{"reason": string}` — chỉ Owner.
pub async fn reject(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OwnItem>> {
    let reason = body.get("reason").and_then(Value::as_str).unwrap_or_default().trim();
    let error = match reason.chars().count() {
        0 => Some("Phải nhập lý do từ chối."),
        n if n > REASON_MAX => Some("Lý do tối đa 500 ký tự."),
        _ => None,
    };
    if let Some(message) = error {
        return Err(laravel::Error::new(422, InvalidInput::new().with("reason", message)));
    }
    Ok(Json(decide(user.id, branch, id, Some(reason.to_owned())).await?))
}
