//! Kiểm chi nhánh được giao (A-05).
//!
//! Owner làm việc trên mọi chi nhánh; Manager/Staff/Kitchen chỉ trên chi nhánh có dòng `user_branches`.
//! Khai báo ở route có tham số `{branch}` (id chi nhánh), sau khai báo vai trò:
//! `route.middleware(require_roles(SERVICE)).middleware(require_branch).group(|route| { ... })`.
//! Trong handler/dịch vụ không có `{branch}` trên đường dẫn thì gọi `branch_access` / `branch_scope`.

use laravel::auth::Auth;
use laravel::db;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde::Deserialize;

use crate::http::error::ApiError;
use crate::models::User;

/// Thông báo khi người dùng không được giao chi nhánh.
pub const NOT_ASSIGNED: &str = "Bạn không được giao chi nhánh này.";

/// Chỉ đúng chuỗi `owner` mới có quyền mọi chi nhánh; vai trò lạ không bao giờ được coi là Owner.
pub fn is_owner(role: &str) -> bool {
    role == "owner"
}

/// Phạm vi chi nhánh người dùng được xem, để lọc các danh sách nhiều chi nhánh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchScope {
    /// Owner: mọi chi nhánh.
    All,
    /// Các chi nhánh được giao (có thể rỗng).
    Only(Vec<i64>),
}

impl BranchScope {
    pub fn contains(&self, branch_id: i64) -> bool {
        match self {
            BranchScope::All => true,
            BranchScope::Only(ids) => ids.contains(&branch_id),
        }
    }
}

/// Phạm vi chi nhánh của `user` (đọc DB mỗi lần, không lưu tạm).
pub async fn branch_scope(user: &User) -> laravel::Result<BranchScope> {
    if is_owner(&user.role) {
        return Ok(BranchScope::All);
    }

    let rows = db::query!("SELECT branch_id FROM user_branches WHERE user_id = {user.id} ORDER BY branch_id")
        .select()
        .await?;
    let ids = rows
        .iter()
        .map(|row| row.try_get("branch_id"))
        .collect::<laravel::Result<Vec<i64>>>()?;
    Ok(BranchScope::Only(ids))
}

/// Kiểm `user` có quyền trên chi nhánh `branch_id`.
/// Owner: 404 nếu chi nhánh không tồn tại. Người khác: 403 nếu không được giao
/// (kể cả khi chi nhánh không tồn tại, để không lộ thông tin).
pub async fn branch_access(user: &User, branch_id: i64) -> laravel::Result<()> {
    if is_owner(&user.role) {
        let found = db::query!("SELECT id FROM branches WHERE id = {branch_id}")
            .select()
            .await?;
        if found.is_empty() {
            return Err(ApiError::not_found("Không tìm thấy chi nhánh."));
        }
        return Ok(());
    }

    let assigned = db::query!("SELECT id FROM user_branches WHERE user_id = {user.id} AND branch_id = {branch_id}")
        .select()
        .await?;
    if assigned.is_empty() {
        return Err(ApiError::forbidden(NOT_ASSIGNED));
    }
    Ok(())
}

/// Tham số `{branch}` trên đường dẫn (đọc theo tên, route có thêm tham số khác vẫn dùng được).
#[derive(Debug, Deserialize)]
pub struct BranchParam {
    pub branch: i64,
}

/// Middleware: chưa đăng nhập → 401; không có quyền trên chi nhánh `{branch}` → 403 (Owner: 404 nếu không tồn tại).
#[middleware]
pub async fn require_branch(
    auth: Auth<User>,
    Params(param): Params<BranchParam>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    branch_access(&user, param.branch).await?;

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_owner_dung_chuoi_moi_la_owner() {
        assert!(is_owner("owner"));
        for role in ["manager", "staff", "kitchen", "Owner", "", "admin"] {
            assert!(!is_owner(role), "{role}");
        }
    }

    #[test]
    fn pham_vi_chi_nhanh() {
        assert!(BranchScope::All.contains(42));
        let only = BranchScope::Only(vec![1, 3]);
        assert!(only.contains(1) && only.contains(3));
        assert!(!only.contains(2));
        assert!(!BranchScope::Only(vec![]).contains(1));
    }
}
