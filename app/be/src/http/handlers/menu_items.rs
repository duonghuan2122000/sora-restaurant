//! Món ăn của menu chung (C-04): Owner tạo/sửa/xem món, kiểm theo bảng nghiệp vụ 4.2.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::categories;
use crate::services::menu_items as rules;

#[derive(Serialize, Clone)]
pub struct Item {
    pub(super) id: i64,
    category_id: i64,
    pub(super) name: String,
    pub(super) price: i64,
    pub(super) compare_price: Option<i64>,
    description: Option<String>,
    image_url: Option<String>,
    labels: Vec<String>,
    station: String,
    status: String,
    time_from: Option<String>,
    time_to: Option<String>,
    sort: i64,
}

pub(super) fn from_row(row: &laravel::db::AnyRow) -> laravel::Result<Item> {
    let labels: Option<String> = row.try_get("labels")?;
    Ok(Item {
        id: row.try_get("id")?,
        category_id: row.try_get("category_id")?,
        name: row.try_get("name")?,
        price: row.try_get("price")?,
        compare_price: row.try_get("compare_price")?,
        description: row.try_get("description")?,
        image_url: row.try_get("image_url")?,
        labels: labels
            .filter(|l| !l.is_empty())
            .map(|l| l.split(',').map(str::to_owned).collect())
            .unwrap_or_default(),
        station: row.try_get("station")?,
        status: row.try_get("status")?,
        time_from: row.try_get("time_from")?,
        time_to: row.try_get("time_to")?,
        sort: row.try_get("sort")?,
    })
}

/// Món chưa xóa của menu chung theo mã.
pub async fn find(id: i64) -> laravel::Result<Item> {
    let row = db::query!(
        "SELECT id, category_id, name, price, compare_price, description, image_url, labels, station, \
         status, time_from, time_to, sort FROM menu_items WHERE id = {id} AND deleted_at IS NULL AND branch_id IS NULL"
    )
    .select_one()
    .await?;
    let Some(row) = row else {
        return Err(ApiError::not_found("Không tìm thấy món."));
    };
    from_row(&row)
}

pub(super) fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

fn text(body: &Value, key: &str, label: &str) -> Result<Option<String>, laravel::Error> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(invalid(key, &format!("{label} phải là chuỗi."))),
    }
}

/// Số nguyên JSON; `Some(None)` khi gửi null.
fn money(body: &Value, key: &str) -> Result<Option<Option<i64>>, laravel::Error> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(v) => match v.as_i64() {
            Some(n) => Ok(Some(Some(rules::round_price(n).map_err(|m| invalid(key, m))?))),
            None => Err(invalid(key, "Giá phải là số nguyên không âm.")),
        },
    }
}

fn choice(
    body: &Value,
    key: &str,
    allowed: &[&str],
    current: Option<&str>,
    default: Option<&str>,
) -> Result<String, laravel::Error> {
    match body.get(key) {
        Some(Value::String(s)) if allowed.contains(&s.as_str()) => Ok(s.clone()),
        Some(_) => Err(invalid(key, "Giá trị không hợp lệ.")),
        None => current
            .or(default)
            .map(str::to_owned)
            .ok_or_else(|| invalid(key, "Trường này là bắt buộc.")),
    }
}

fn time_field(body: &Value, key: &str, current: Option<String>) -> Result<Option<String>, laravel::Error> {
    match body.get(key) {
        None => Ok(current),
        Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.trim().to_owned())),
        Some(_) => Err(invalid(key, "Giờ phải là chuỗi HH:MM.")),
    }
}

pub(super) struct Draft {
    pub(super) category_id: i64,
    pub(super) name: String,
    pub(super) price: i64,
    pub(super) compare_price: Option<i64>,
    pub(super) description: Option<String>,
    pub(super) image_url: Option<String>,
    pub(super) labels: Vec<String>,
    pub(super) station: String,
    pub(super) status: String,
    pub(super) window: Option<(String, String)>,
}

/// Gộp body vào món hiện có (hoặc mặc định khi tạo) rồi kiểm toàn bộ.
pub(super) async fn merge(body: &Value, current: Option<&Item>, branch: Option<i64>) -> laravel::Result<Draft> {
    let category_id = match body.get("category_id") {
        Some(v) => v
            .as_i64()
            .ok_or_else(|| invalid("category_id", "Danh mục không hợp lệ."))?,
        None => current
            .map(|c| c.category_id)
            .ok_or_else(|| invalid("category_id", "Danh mục là bắt buộc."))?,
    };
    let exists = db::query!(
        "SELECT COUNT(*) FROM categories WHERE id = {category_id} AND deleted_at IS NULL AND branch_id IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    if exists == 0 {
        return Err(invalid("category_id", "Danh mục không tồn tại."));
    }

    let name = match text(body, "name", "Tên món")? {
        Some(s) => rules::clean_name(&s).map_err(|m| invalid("name", m))?,
        None => match current {
            Some(c) if body.get("name").is_none() => c.name.clone(),
            _ => return Err(invalid("name", "Tên món là bắt buộc.")),
        },
    };
    if rules::name_taken(category_id, &name, current.map(|c| c.id), branch).await? {
        return Err(invalid("name", "Tên món đã tồn tại trong danh mục."));
    }

    let price = match money(body, "price")? {
        Some(Some(p)) => p,
        Some(None) => return Err(invalid("price", "Giá là bắt buộc.")),
        None => current
            .map(|c| c.price)
            .ok_or_else(|| invalid("price", "Giá là bắt buộc."))?,
    };
    let compare_price = money(body, "compare_price")?.unwrap_or_else(|| current.and_then(|c| c.compare_price));
    rules::check_compare(price, compare_price).map_err(|m| invalid("compare_price", m))?;

    let description = match body.get("description") {
        None => current.and_then(|c| c.description.clone()),
        Some(Value::Null) => None,
        Some(Value::String(s)) => rules::clean_description(s).map_err(|m| invalid("description", m))?,
        Some(_) => return Err(invalid("description", "Mô tả phải là chuỗi.")),
    };

    let image_url = match body.get("image_url") {
        None => current.and_then(|c| c.image_url.clone()),
        Some(Value::Null) => None,
        Some(Value::String(s)) => rules::clean_image(s).map_err(|m| invalid("image_url", m))?,
        Some(_) => return Err(invalid("image_url", "Đường dẫn ảnh phải là chuỗi.")),
    };

    let labels = match body.get("labels") {
        None => current.map(|c| c.labels.clone()).unwrap_or_default(),
        Some(Value::Null) => Vec::new(),
        Some(Value::Array(list)) => {
            let list = list
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| invalid("labels", "Nhãn phải là chuỗi."))
                })
                .collect::<Result<Vec<_>, _>>()?;
            rules::clean_labels(&list).map_err(|m| invalid("labels", m))?
        }
        Some(_) => return Err(invalid("labels", "Nhãn phải là danh sách.")),
    };

    let station = choice(
        body,
        "station",
        &rules::STATIONS,
        current.map(|c| c.station.as_str()),
        None,
    )?;
    let status = choice(
        body,
        "status",
        &rules::STATUSES,
        current.map(|c| c.status.as_str()),
        Some("on_sale"),
    )?;

    let from = time_field(body, "time_from", current.and_then(|c| c.time_from.clone()))?;
    let to = time_field(body, "time_to", current.and_then(|c| c.time_to.clone()))?;
    let window = categories::clean_window(from.as_deref(), to.as_deref()).map_err(|(f, m)| invalid(f, m))?;

    Ok(Draft {
        category_id,
        name,
        price,
        compare_price,
        description,
        image_url,
        labels,
        station,
        status,
        window,
    })
}

struct BranchScope {
    all: Vec<i64>,
    selected: Vec<i64>,
}

/// `branch_ids` tùy chọn (C-16): vắng/`null` = tất cả chi nhánh; mảng id = chỉ các chi nhánh đó.
async fn branch_scope(body: &Value) -> laravel::Result<Option<BranchScope>> {
    let Some(raw) = body.get("branch_ids").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let Value::Array(list) = raw else {
        return Err(invalid("branch_ids", "Danh sách chi nhánh phải là mảng số."));
    };
    let mut selected = list
        .iter()
        .map(|v| {
            v.as_i64()
                .ok_or_else(|| invalid("branch_ids", "Danh sách chi nhánh phải là mảng số."))
        })
        .collect::<Result<Vec<_>, _>>()?;
    selected.sort_unstable();
    selected.dedup();
    if selected.is_empty() {
        return Err(invalid("branch_ids", "Chọn ít nhất một chi nhánh."));
    }
    let rows = db::query!("SELECT id FROM branches ORDER BY id").select().await?;
    let all = rows
        .iter()
        .map(|row| row.try_get::<i64>("id"))
        .collect::<laravel::Result<Vec<_>>>()?;
    if selected.iter().any(|id| !all.contains(id)) {
        return Err(invalid("branch_ids", "Chi nhánh không tồn tại."));
    }
    Ok(Some(BranchScope { all, selected }))
}

/// GET /menu/items/{id}
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Item>> {
    Ok(Json(find(id).await?))
}

/// POST /menu/items
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Item>)> {
    let d = merge(&body, None, None).await?;
    let scope = branch_scope(&body).await?;
    let key = d.name.to_lowercase();
    let labels = d.labels.join(",");
    let sort = rules::next_sort(d.category_id).await?;
    let (from, to) = d.window.clone().unzip();

    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, compare_price, description, image_url, labels, \
         station, status, time_from, time_to, sort) VALUES ({d.category_id}, {d.name}, {key}, {d.price}, \
         {d.compare_price}, {d.description}, {d.image_url}, {labels}, {d.station}, {d.status}, {from}, {to}, {sort})"
    )
    .insert()
    .await?;

    let id = db::query!(
        "SELECT MAX(id) FROM menu_items WHERE category_id = {d.category_id} AND name_key = {key} AND deleted_at IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or_default();
    if let Some(scope) = &scope {
        let enabled = false;
        for branch in rules::excluded_branches(&scope.all, &scope.selected) {
            db::query!(
                "INSERT INTO branch_item_overrides (branch_id, item_id, enabled, created_at, updated_at) \
                 VALUES ({branch}, {id}, {enabled}, NOW(), NOW())"
            )
            .insert()
            .await?;
        }
    }
    let created = find(id).await?;

    audit::record(
        AuditEntry::new("menu_item.create", "menu_item")
            .user(user.id)
            .entity_id(id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /menu/items/{id} — sửa từng phần.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Item>> {
    let before = find(id).await?;
    let d = merge(&body, Some(&before), None).await?;
    let key = d.name.to_lowercase();
    let labels = d.labels.join(",");
    let sort = if d.category_id == before.category_id {
        before.sort
    } else {
        rules::next_sort(d.category_id).await?
    };
    let (from, to) = d.window.clone().unzip();

    db::query!(
        "UPDATE menu_items SET category_id = {d.category_id}, name = {d.name}, name_key = {key}, price = {d.price}, \
         compare_price = {d.compare_price}, description = {d.description}, image_url = {d.image_url}, labels = {labels}, \
         station = {d.station}, status = {d.status}, time_from = {from}, time_to = {to}, sort = {sort}, \
         updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;

    let after = find(id).await?;
    rules::record_price_change(id, None, Some(before.price), after.price, user.id).await?;
    audit::record(
        AuditEntry::new("menu_item.update", "menu_item")
            .user(user.id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// POST /menu/items/{id}/duplicate — nhân bản món (C-15): sao thuộc tính + nhóm tùy chọn gắn (C-11),
/// tên thêm hậu tố " (bản sao)", trạng thái Đang bán, xếp cuối danh mục.
pub async fn duplicate(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<(StatusCode, Json<Item>)> {
    let before = find(id).await?;
    let name = rules::duplicate_name(&before.name).map_err(|m| invalid("name", m))?;
    let key = name.to_lowercase();
    let labels = before.labels.join(",");
    let sort = rules::next_sort(before.category_id).await?;
    let status = "on_sale";

    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, compare_price, description, image_url, labels, \
         station, status, time_from, time_to, sort) VALUES ({before.category_id}, {name}, {key}, {before.price}, \
         {before.compare_price}, {before.description}, {before.image_url}, {labels}, {before.station}, {status}, \
         {before.time_from}, {before.time_to}, {sort})"
    )
    .insert()
    .await?;

    let new_id = db::query!(
        "SELECT MAX(id) FROM menu_items WHERE category_id = {before.category_id} AND name_key = {key} \
         AND deleted_at IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or_default();

    db::query!(
        "INSERT INTO item_option_groups (item_id, group_id, sort) \
         SELECT {new_id}, group_id, sort FROM item_option_groups WHERE item_id = {id}"
    )
    .insert()
    .await?;

    let created = find(new_id).await?;
    audit::record(
        AuditEntry::new("menu_item.duplicate", "menu_item")
            .user(user.id)
            .entity_id(new_id)
            .before(json!({"id": before.id, "name": before.name}))
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[laravel::query]
pub struct ItemFilter {
    category_id: Option<i64>,
    status: Option<String>,
    q: Option<String>,
}

/// GET /menu/items?category_id=&status=&q= — món chưa xóa của menu chung, theo danh mục rồi thứ tự.
pub async fn index(Query(filter): Query<ItemFilter>) -> laravel::Result<Json<Vec<Item>>> {
    // Ký tự đại diện của LIKE được escape để tìm đúng chuỗi người dùng nhập.
    let pattern = filter
        .q
        .map(|q| {
            q.trim()
                .to_lowercase()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        })
        .filter(|q| !q.is_empty());
    let rows = db::query!(
        "SELECT id, category_id, name, price, compare_price, description, image_url, labels, station, status, \
         time_from, time_to, sort FROM menu_items \
         WHERE deleted_at IS NULL AND branch_id IS NULL \
         AND ({filter.category_id} IS NULL OR category_id = {filter.category_id}) \
         AND ({filter.status} IS NULL OR status = {filter.status}) \
         AND ({pattern} IS NULL OR name_key LIKE CONCAT('%', {pattern}, '%')) \
         ORDER BY category_id, sort, id"
    )
    .select()
    .await?;
    Ok(Json(rows.iter().map(from_row).collect::<laravel::Result<_>>()?))
}

/// DELETE /menu/items/{id} — xóa mềm (BR-10): đơn cũ vẫn giữ tên/giá snapshot.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    let before = find(id).await?;
    rules::soft_delete(id).await?;

    audit::record(
        AuditEntry::new("menu_item.delete", "menu_item")
            .user(user.id)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /menu/items/reorder — body `{ "category_id": n, "ids": [...] }`: toàn bộ món của danh mục theo thứ tự mới.
pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Vec<Item>>> {
    let category_id = body
        .get("category_id")
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid("category_id", "Danh mục không hợp lệ."))?;
    let ids: Vec<i64> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().map(Value::as_i64).collect())
        .ok_or_else(|| invalid("ids", "Danh sách món phải là mảng số."))?;

    let before = list_in_category(category_id).await?;
    let existing: Vec<i64> = before.iter().map(|item| item.id).collect();
    rules::check_order(&ids, &existing).map_err(|m| invalid("ids", m))?;

    for (index, id) in ids.iter().enumerate() {
        let sort = index as i64 + 1;
        db::query!("UPDATE menu_items SET sort = {sort}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
    }

    let after = list_in_category(category_id).await?;
    audit::record(
        AuditEntry::new("menu_item.reorder", "category")
            .user(user.id)
            .entity_id(category_id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

async fn list_in_category(category_id: i64) -> laravel::Result<Vec<Item>> {
    let rows = db::query!(
        "SELECT id, category_id, name, price, compare_price, description, image_url, labels, station, status, \
         time_from, time_to, sort FROM menu_items \
         WHERE category_id = {category_id} AND deleted_at IS NULL AND branch_id IS NULL ORDER BY sort, id"
    )
    .select()
    .await?;
    rows.iter().map(from_row).collect()
}
