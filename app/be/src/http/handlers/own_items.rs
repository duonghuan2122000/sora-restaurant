//! Món riêng chi nhánh (P-02): tạo/sửa ở trạng thái Nháp và gửi Owner duyệt. Duyệt/từ chối ở P-04.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::handlers::menu_items::{Item, from_row, merge};
use crate::models::User;
use crate::services::menu_items as rules;

#[derive(Serialize)]
pub struct OwnItem {
    #[serde(flatten)]
    item: Item,
    approval_status: String,
    /// Lý do của lần gửi duyệt gần nhất, chỉ có khi đang bị từ chối.
    reject_reason: Option<String>,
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
            let reason: Option<String> = row.try_get("reject_reason")?;
            Ok(OwnItem {
                item: from_row(row)?,
                reject_reason: reason.filter(|_| approval_status == "rejected"),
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

/// Khóa dòng món (trong transaction) và chỉ cho đi tiếp khi còn Nháp hoặc Từ chối.
async fn lock_editable(branch: i64, id: i64) -> laravel::Result<OwnItem> {
    db::query!("SELECT id FROM menu_items WHERE id = {id} AND branch_id = {branch} FOR UPDATE")
        .select_one()
        .await?;
    let own = find(branch, id).await?;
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

/// PUT /branches/{branch}/own-items/{id} — sửa từng phần, giữ nguyên trạng thái duyệt.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OwnItem>> {
    let after = db::transaction(async |_tx| {
        let before = lock_editable(branch, id).await?;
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
    Ok(Json(after))
}
