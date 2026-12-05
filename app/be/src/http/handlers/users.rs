//! Quản lý nhân viên (A-07): danh sách, tạo, sửa. Chỉ Owner và Manager (khai báo ở route).
//!
//! Owner thấy và thao tác trên mọi nhân viên (trừ tài khoản owner). Manager chỉ trên người được giao ít nhất
//! một chi nhánh của mình, chỉ tạo staff/kitchen và chỉ giao chi nhánh trong phạm vi. Nhân viên bếp (A-08) thuộc
//! đúng một chi nhánh và có một trạm chế biến.
//! Khóa/mở tài khoản và đặt lại mật khẩu (A-09) cũng nằm ở đây.

use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Sometimes};
use serde::Serialize;
use serde_json::json;

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::{BranchScope, NOT_ASSIGNED, branch_scope, is_owner};
use crate::models::User;

/// Vai trò được tạo/đổi qua API này; tài khoản owner không tạo qua đây.
pub const ASSIGNABLE_ROLES: [&str; 3] = ["manager", "staff", "kitchen"];
/// Vai trò Manager được phép tạo.
const MANAGER_ROLES: [&str; 2] = ["staff", "kitchen"];

/// Trạm chế biến của nhân viên bếp: Bếp, Bar, Quầy.
pub const STATIONS: [&str; 3] = ["kitchen", "bar", "counter"];

const MAX_PER_PAGE: u32 = 100;
const OUT_OF_SCOPE: &str = "Bạn không được quản lý nhân viên này.";

#[derive(Serialize)]
pub struct AccountBranch {
    id: i64,
    code: String,
    name: String,
    station: Option<String>,
}

#[derive(Serialize)]
pub struct StaffAccount {
    id: i64,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    role: String,
    active: bool,
    branches: Vec<AccountBranch>,
}

#[derive(Serialize)]
pub struct StaffPage {
    data: Vec<StaffAccount>,
    page: u32,
    per_page: u32,
    total: usize,
}

#[laravel::query]
pub struct StaffFilters {
    role: Option<String>,
    branch: Option<i64>,
    active: Option<bool>,
    q: Option<String>,
    #[default = 1]
    page: u32,
    #[default = 20]
    per_page: u32,
}

/// Trạm gán cho một chi nhánh được giao.
#[laravel::input]
pub struct StationAssignment {
    branch_id: i64,
    station: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreStaff {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(20))]
    phone: Option<String>,
    #[validate(required, password)]
    password: Password,
    #[validate(required)]
    role: String,
    branches: Vec<i64>,
    stations: Option<Vec<StationAssignment>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateStaff {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(email, max_length(255))]
    email: Sometimes<Option<String>>,
    #[validate(max_length(20))]
    phone: Sometimes<Option<String>>,
    #[validate(required)]
    role: Sometimes<String>,
    branches: Sometimes<Vec<i64>>,
    stations: Sometimes<Vec<StationAssignment>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required, password)]
    password: Password,
}

/// Email lưu chữ thường (đăng nhập tra cứu chữ thường); rỗng → `None`.
pub fn normalize_email(email: Option<&str>) -> Option<String> {
    email.map(|e| e.trim().to_lowercase()).filter(|e| !e.is_empty())
}

/// Số điện thoại bỏ mọi khoảng trắng (đăng nhập tra cứu đã bỏ khoảng trắng); rỗng → `None`.
pub fn normalize_phone(phone: Option<&str>) -> Option<String> {
    phone
        .map(|p| p.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .filter(|p| !p.is_empty())
}

/// Bỏ trùng, giữ thứ tự xuất hiện.
fn dedupe(ids: &[i64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        if !out.contains(id) {
            out.push(*id);
        }
    }
    out
}

/// Vai trò mà `actor_role` được phép đặt cho người khác.
pub fn role_allowed(actor_role: &str, target_role: &str) -> bool {
    if is_owner(actor_role) {
        ASSIGNABLE_ROLES.contains(&target_role)
    } else {
        MANAGER_ROLES.contains(&target_role)
    }
}

/// Chi nhánh được giao sau khi Manager sửa: giữ phần ngoài phạm vi Manager, thay phần trong phạm vi bằng `requested`.
pub fn merge_branches(current: &[i64], requested: &[i64], scope: &BranchScope) -> Vec<i64> {
    let mut out: Vec<i64> = current.iter().copied().filter(|id| !scope.contains(*id)).collect();
    for id in requested {
        if !out.contains(id) {
            out.push(*id);
        }
    }
    out.sort_unstable();
    out
}

/// Trạm theo chi nhánh sau khi kiểm quy tắc nhân viên bếp; lỗi là `(trường, thông báo)`.
/// `require` bật khi tạo/đổi vai trò/đổi chi nhánh/đổi trạm: bếp phải có đúng một chi nhánh và trạm cho chi nhánh đó.
pub fn validate_kitchen(
    role: &str,
    branches: &[i64],
    requested: &[StationAssignment],
    require: bool,
) -> Result<BTreeMap<i64, String>, (&'static str, &'static str)> {
    let mut stations = BTreeMap::new();
    for item in requested {
        let station = item.station.as_deref().unwrap_or_default();
        if !STATIONS.contains(&station) {
            return Err(("stations", "Trạm không hợp lệ."));
        }
        if !branches.contains(&item.branch_id) {
            return Err(("stations", "Trạm gán cho chi nhánh không được giao."));
        }
        stations.insert(item.branch_id, station.to_owned());
    }
    if role != "kitchen" {
        return if stations.is_empty() {
            Ok(stations)
        } else {
            Err(("stations", "Chỉ nhân viên bếp có trạm."))
        };
    }
    if require {
        if branches.len() != 1 {
            return Err(("branches", "Nhân viên bếp chỉ thuộc một chi nhánh."));
        }
        if !stations.contains_key(&branches[0]) {
            return Err(("stations", "Cần chọn trạm cho nhân viên bếp."));
        }
    }
    Ok(stations)
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

fn forbidden_scope() -> laravel::Error {
    ApiError::forbidden(OUT_OF_SCOPE)
}

/// Nạp nhân viên (kèm chi nhánh) theo danh sách id, giữ thứ tự `ids`.
async fn load_accounts(ids: &[i64]) -> laravel::Result<Vec<StaffAccount>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = db::query!("SELECT id, name, email, phone, role, active FROM users WHERE id IN ({...ids})")
        .select()
        .await?;
    let mut accounts: BTreeMap<i64, StaffAccount> = BTreeMap::new();
    for row in &rows {
        let id: i64 = row.try_get("id")?;
        accounts.insert(
            id,
            StaffAccount {
                id,
                name: row.try_get("name")?,
                email: row.try_get("email")?,
                phone: row.try_get("phone")?,
                role: row.try_get("role")?,
                active: row.try_get("active")?,
                branches: Vec::new(),
            },
        );
    }

    let rows = db::query!(
        "SELECT ub.user_id, b.id, b.code, b.name, ub.station FROM user_branches ub \
         JOIN branches b ON b.id = ub.branch_id WHERE ub.user_id IN ({...ids}) ORDER BY b.id"
    )
    .select()
    .await?;
    for row in &rows {
        let user_id: i64 = row.try_get("user_id")?;
        if let Some(account) = accounts.get_mut(&user_id) {
            account.branches.push(AccountBranch {
                id: row.try_get("id")?,
                code: row.try_get("code")?,
                name: row.try_get("name")?,
                station: row.try_get("station")?,
            });
        }
    }

    Ok(ids.iter().filter_map(|id| accounts.remove(id)).collect())
}

async fn load_account(id: i64) -> laravel::Result<StaffAccount> {
    load_accounts(&[id])
        .await?
        .pop()
        .ok_or_else(|| ApiError::not_found("Không tìm thấy nhân viên."))
}

async fn assigned_branches(user_id: i64) -> laravel::Result<Vec<i64>> {
    let rows = db::query!("SELECT branch_id FROM user_branches WHERE user_id = {user_id} ORDER BY branch_id")
        .select()
        .await?;
    rows.iter().map(|row| row.try_get("branch_id")).collect()
}

/// Id người dùng (không phải owner) khớp bộ lọc, đã sắp theo id, trong phạm vi `scope`.
async fn matching_ids(scope: &BranchScope, filters: &StaffFilters) -> laravel::Result<Vec<i64>> {
    let role = filters.role.clone().filter(|r| !r.trim().is_empty());
    let active = filters.active;
    let pattern = filters
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")));
    let branch = filters.branch;

    let rows = match scope {
        BranchScope::Only(ids) if ids.is_empty() => return Ok(Vec::new()),
        BranchScope::Only(ids) => {
            db::query!(
                "SELECT id FROM users WHERE role <> 'owner' \
                 AND ({role} IS NULL OR role = {role}) \
                 AND ({active} IS NULL OR active = {active}) \
                 AND ({pattern} IS NULL OR name LIKE {pattern} OR email LIKE {pattern} OR phone LIKE {pattern}) \
                 AND ({branch} IS NULL OR id IN (SELECT user_id FROM user_branches WHERE branch_id = {branch})) \
                 AND id IN (SELECT user_id FROM user_branches WHERE branch_id IN ({...ids})) \
                 ORDER BY id"
            )
            .select()
            .await?
        }
        BranchScope::All => {
            db::query!(
                "SELECT id FROM users WHERE role <> 'owner' \
                 AND ({role} IS NULL OR role = {role}) \
                 AND ({active} IS NULL OR active = {active}) \
                 AND ({pattern} IS NULL OR name LIKE {pattern} OR email LIKE {pattern} OR phone LIKE {pattern}) \
                 AND ({branch} IS NULL OR id IN (SELECT user_id FROM user_branches WHERE branch_id = {branch})) \
                 ORDER BY id"
            )
            .select()
            .await?
        }
    };

    rows.iter().map(|row| row.try_get("id")).collect()
}

/// GET /users — danh sách nhân viên theo phạm vi chi nhánh của người gọi.
pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<StaffFilters>,
) -> laravel::Result<Json<StaffPage>> {
    let scope = branch_scope(&actor).await?;
    if let Some(branch) = filters.branch
        && !scope.contains(branch)
    {
        return Err(ApiError::forbidden(NOT_ASSIGNED));
    }

    let page = filters.page.max(1);
    let per_page = filters.per_page.clamp(1, MAX_PER_PAGE);
    let ids = matching_ids(&scope, &filters).await?;
    let total = ids.len();
    let start = ((page - 1) as usize).saturating_mul(per_page as usize).min(total);
    let end = (start + per_page as usize).min(total);

    Ok(Json(StaffPage {
        data: load_accounts(&ids[start..end]).await?,
        page,
        per_page,
        total,
    }))
}

/// Kiểm các id chi nhánh có thật; trả lỗi 422 theo trường `branches` nếu thiếu/không tồn tại.
async fn check_branches_exist(ids: &[i64]) -> laravel::Result<()> {
    if ids.is_empty() {
        return Err(invalid("branches", "Cần giao ít nhất một chi nhánh."));
    }
    let rows = db::query!("SELECT id FROM branches WHERE id IN ({...ids})")
        .select()
        .await?;
    if rows.len() != ids.len() {
        return Err(invalid("branches", "Có chi nhánh không tồn tại."));
    }
    Ok(())
}

/// Email/số điện thoại phải chưa có người khác dùng (`except` là id đang sửa).
async fn check_unique_contact(
    email: &Option<String>,
    phone: &Option<String>,
    except: Option<i64>,
) -> laravel::Result<()> {
    let except = except.unwrap_or(0);
    let mut errors = InvalidInput::new();

    if let Some(email) = email {
        let rows = db::query!("SELECT id FROM users WHERE email = {email} AND id <> {except}")
            .select()
            .await?;
        if !rows.is_empty() {
            errors.add("email", "Email đã được sử dụng.");
        }
    }
    if let Some(phone) = phone {
        let rows = db::query!("SELECT id FROM users WHERE phone = {phone} AND id <> {except}")
            .select()
            .await?;
        if !rows.is_empty() {
            errors.add("phone", "Số điện thoại đã được sử dụng.");
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}

async fn replace_branches(user_id: i64, wanted: &[i64]) -> laravel::Result<()> {
    let current = assigned_branches(user_id).await?;
    for branch_id in current.iter().filter(|id| !wanted.contains(id)) {
        db::query!("DELETE FROM user_branches WHERE user_id = {user_id} AND branch_id = {branch_id}")
            .delete()
            .await?;
    }
    for branch_id in wanted.iter().filter(|id| !current.contains(id)) {
        db::query!(
            "INSERT INTO user_branches (user_id, branch_id, created_at, updated_at) \
             VALUES ({user_id}, {branch_id}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }
    Ok(())
}

async fn apply_stations(user_id: i64, stations: &BTreeMap<i64, String>) -> laravel::Result<()> {
    for (branch_id, station) in stations {
        db::query!(
            "UPDATE user_branches SET station = {station} WHERE user_id = {user_id} AND branch_id = {branch_id}"
        )
        .update()
        .await?;
    }
    Ok(())
}

fn audit_snapshot(account: &StaffAccount) -> serde_json::Value {
    json!({
        "name": account.name,
        "email": account.email,
        "phone": account.phone,
        "role": account.role,
        "branches": account.branches.iter().map(|b| b.id).collect::<Vec<_>>(),
        "stations": account.branches.iter().map(|b| json!({"branch_id": b.id, "station": b.station})).collect::<Vec<_>>(),
    })
}

/// POST /users — tạo nhân viên.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<StoreStaff>,
) -> laravel::Result<(StatusCode, Json<StaffAccount>)> {
    let email = normalize_email(form.email.as_deref());
    let phone = normalize_phone(form.phone.as_deref());
    if email.is_none() && phone.is_none() {
        return Err(invalid("email", "Cần nhập email hoặc số điện thoại."));
    }
    if !is_owner(&actor.role) && !role_allowed(&actor.role, &form.role) {
        return Err(ApiError::forbidden("Bạn không được tạo tài khoản với vai trò này."));
    }
    if !ASSIGNABLE_ROLES.contains(&form.role.as_str()) {
        return Err(invalid("role", "Vai trò không hợp lệ."));
    }

    let branches = dedupe(&form.branches);
    check_branches_exist(&branches).await?;

    let scope = branch_scope(&actor).await?;
    if branches.iter().any(|id| !scope.contains(*id)) {
        return Err(ApiError::forbidden(NOT_ASSIGNED));
    }
    let stations = validate_kitchen(
        &form.role,
        &branches,
        form.stations.as_deref().unwrap_or_default(),
        true,
    )
    .map_err(|(field, message)| invalid(field, message))?;

    check_unique_contact(&email, &phone, None).await?;

    let id = db::transaction(async |_tx| {
        let user = create!(User {
            name: form.name.trim().to_owned(),
            email: email,
            phone: phone,
            password: &form.password,
            role: form.role.clone(),
            active: true
        })
        .await?;
        replace_branches(user.id, &branches).await?;
        apply_stations(user.id, &stations).await?;
        laravel::Result::Ok(user.id)
    })
    .await?;

    let account = load_account(id).await?;
    audit::record(
        AuditEntry::new("user.create", "user")
            .user(actor.id)
            .entity_id(id)
            .after(audit_snapshot(&account)),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(account)))
}

/// PATCH /users/{user} — sửa một phần; không đụng trạng thái hoạt động và mật khẩu (A-09).
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<UpdateStaff>,
) -> laravel::Result<Json<StaffAccount>> {
    let actor_is_owner = is_owner(&actor.role);
    let scope = branch_scope(&actor).await?;

    let Some(before) = load_accounts(&[id]).await?.pop() else {
        return Err(if actor_is_owner {
            ApiError::not_found("Không tìm thấy nhân viên.")
        } else {
            forbidden_scope()
        });
    };
    let current_branches: Vec<i64> = before.branches.iter().map(|b| b.id).collect();
    if is_owner(&before.role) || !current_branches.iter().any(|b| scope.contains(*b)) && !actor_is_owner {
        return Err(forbidden_scope());
    }

    let name = form
        .name
        .present()
        .map(|n| n.trim().to_owned())
        .unwrap_or(before.name.clone());
    let email = match form.email.present() {
        Some(value) => normalize_email(value.as_deref()),
        None => before.email.clone(),
    };
    let phone = match form.phone.present() {
        Some(value) => normalize_phone(value.as_deref()),
        None => before.phone.clone(),
    };
    if email.is_none() && phone.is_none() {
        return Err(invalid("email", "Cần nhập email hoặc số điện thoại."));
    }

    let role = match form.role.present() {
        Some(role) if *role != before.role => {
            if !actor_is_owner {
                return Err(ApiError::forbidden("Chỉ Owner được đổi vai trò."));
            }
            if !ASSIGNABLE_ROLES.contains(&role.as_str()) {
                return Err(invalid("role", "Vai trò không hợp lệ."));
            }
            role.clone()
        }
        _ => before.role.clone(),
    };

    let branches = match form.branches.present() {
        Some(requested) => {
            let requested = dedupe(requested);
            if requested.iter().any(|b| !scope.contains(*b)) {
                return Err(ApiError::forbidden(NOT_ASSIGNED));
            }
            let merged = if actor_is_owner {
                requested
            } else {
                merge_branches(&current_branches, &requested, &scope)
            };
            check_branches_exist(&merged).await?;
            merged
        }
        None => current_branches.clone(),
    };

    let requested = form.stations.present();
    if requested.is_some_and(|items| items.iter().any(|item| !scope.contains(item.branch_id))) {
        return Err(ApiError::forbidden(NOT_ASSIGNED));
    }
    let require =
        role == "kitchen" && (role != before.role || form.branches.present().is_some() || requested.is_some());
    let stations = validate_kitchen(
        &role,
        &branches,
        requested.map(Vec::as_slice).unwrap_or_default(),
        require,
    )
    .map_err(|(field, message)| invalid(field, message))?;
    let clear_stations = before.role == "kitchen" && role != "kitchen";

    check_unique_contact(&email, &phone, Some(id)).await?;

    db::transaction(async |_tx| {
        db::query!(
            "UPDATE users SET name = {name}, email = {email}, phone = {phone}, role = {role}, \
             updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        replace_branches(id, &branches).await?;
        if clear_stations {
            db::query!("UPDATE user_branches SET station = NULL WHERE user_id = {id}")
                .update()
                .await?;
        }
        apply_stations(id, &stations).await?;
        laravel::Result::Ok(())
    })
    .await?;

    let account = load_account(id).await?;
    audit::record(
        AuditEntry::new("user.update", "user")
            .user(actor.id)
            .entity_id(id)
            .before(audit_snapshot(&before))
            .after(audit_snapshot(&account)),
    )
    .await?;

    Ok(Json(account))
}

/// Nạp nhân viên mà `actor` được phép khóa/mở/đặt lại mật khẩu (A-09).
///
/// Owner: id không có → 404. Manager: ngoài phạm vi hoặc không tồn tại → 403, chỉ staff/kitchen.
/// Không ai tác động tài khoản owner hoặc chính mình.
async fn load_manageable(actor: &User, id: i64) -> laravel::Result<StaffAccount> {
    let actor_is_owner = is_owner(&actor.role);
    let scope = branch_scope(actor).await?;

    let Some(target) = load_accounts(&[id]).await?.pop() else {
        return Err(if actor_is_owner {
            ApiError::not_found("Không tìm thấy nhân viên.")
        } else {
            forbidden_scope()
        });
    };
    if is_owner(&target.role) || target.id == actor.id {
        return Err(ApiError::forbidden("Không thể thao tác trên tài khoản này."));
    }
    if !actor_is_owner
        && (!target.branches.iter().any(|b| scope.contains(b.id)) || !MANAGER_ROLES.contains(&target.role.as_str()))
    {
        return Err(forbidden_scope());
    }
    Ok(target)
}

async fn set_active(actor: User, id: i64, active: bool) -> laravel::Result<Json<StaffAccount>> {
    let before = load_manageable(&actor, id).await?;
    db::query!("UPDATE users SET active = {active}, updated_at = NOW() WHERE id = {id}")
        .update()
        .await?;
    let account = load_account(id).await?;
    let action = if active { "user.activate" } else { "user.deactivate" };
    audit::record(
        AuditEntry::new(action, "user")
            .user(actor.id)
            .entity_id(id)
            .before(json!({ "active": before.active }))
            .after(json!({ "active": account.active })),
    )
    .await?;
    Ok(Json(account))
}

/// POST /users/{user}/deactivate — khóa tài khoản (không đăng nhập được, phiên bị đăng xuất ở yêu cầu kế tiếp).
pub async fn deactivate(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<StaffAccount>> {
    set_active(actor, id, false).await
}

/// POST /users/{user}/activate — mở khóa tài khoản.
pub async fn activate(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<StaffAccount>> {
    set_active(actor, id, true).await
}

/// POST /users/{user}/password — đặt lại mật khẩu; hủy "ghi nhớ đăng nhập"; nhật ký không chứa mật khẩu.
pub async fn reset_password(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<StaffAccount>> {
    let target = load_manageable(&actor, id).await?;
    let hash = hash::make(&form.password).await?;
    db::query!("UPDATE users SET password = {hash}, remember_token = NULL, updated_at = NOW() WHERE id = {id}")
        .update()
        .await?;
    audit::record(
        AuditEntry::new("user.reset_password", "user")
            .user(actor.id)
            .entity_id(id)
            .before(json!({ "active": target.active }))
            .after(json!({ "active": target.active })),
    )
    .await?;
    Ok(Json(load_account(id).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chuan_hoa_email_va_phone() {
        assert_eq!(
            normalize_email(Some("  Lan@Sora.TEST ")).as_deref(),
            Some("lan@sora.test")
        );
        assert_eq!(normalize_email(Some("   ")), None);
        assert_eq!(normalize_email(None), None);
        assert_eq!(normalize_phone(Some("0900 000 001")).as_deref(), Some("0900000001"));
        assert_eq!(normalize_phone(Some(" ")), None);
    }

    #[test]
    fn vai_tro_duoc_phep_dat() {
        assert!(role_allowed("owner", "manager"));
        assert!(role_allowed("owner", "kitchen"));
        assert!(!role_allowed("owner", "owner"));
        assert!(!role_allowed("owner", "admin"));
        assert!(role_allowed("manager", "staff"));
        assert!(role_allowed("manager", "kitchen"));
        assert!(!role_allowed("manager", "manager"));
        assert!(!role_allowed("manager", "owner"));
    }

    #[test]
    fn gop_chi_nhanh_giu_phan_ngoai_pham_vi() {
        let scope = BranchScope::Only(vec![1, 2]);
        assert_eq!(merge_branches(&[1, 3], &[2], &scope), vec![2, 3]);
        assert_eq!(merge_branches(&[1], &[1, 2], &scope), vec![1, 2]);
        assert_eq!(merge_branches(&[1], &[], &scope), Vec::<i64>::new());
    }

    fn assign(branch_id: i64, station: &str) -> StationAssignment {
        StationAssignment {
            branch_id,
            station: Some(station.to_owned()),
        }
    }

    #[test]
    fn quy_tac_nhan_vien_bep() {
        assert!(validate_kitchen("kitchen", &[1], &[assign(1, "bar")], true).is_ok());
        assert_eq!(validate_kitchen("kitchen", &[1], &[], true).unwrap_err().0, "stations");
        assert_eq!(
            validate_kitchen("kitchen", &[1, 2], &[assign(1, "bar")], true)
                .unwrap_err()
                .0,
            "branches"
        );
        assert!(validate_kitchen("kitchen", &[1], &[assign(1, "xyz")], true).is_err());
        assert!(validate_kitchen("kitchen", &[1], &[assign(2, "bar")], true).is_err());
        assert!(validate_kitchen("kitchen", &[1, 2], &[], false).is_ok());
        assert!(validate_kitchen("staff", &[1], &[assign(1, "bar")], false).is_err());
        assert!(validate_kitchen("staff", &[1], &[], true).is_ok());
    }

    #[test]
    fn bo_trung_giu_thu_tu() {
        assert_eq!(dedupe(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
    }
}
