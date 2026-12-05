//! Kiểm vai trò theo nhóm route (A-04).
//!
//! Khai báo ngay ở route: `route.middleware(require_roles(MANAGEMENT)).group(|route| { ... })`.
//! Chưa đăng nhập → 401 `unauthenticated`; vai trò không được phép (hoặc lạ) → 403 `forbidden`.
//! Chỉ dùng cho route có session (nhóm `web`). Kiểm chi nhánh được giao là việc của A-05.

use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::http::error::ApiError;
use crate::models::User;

/// Vai trò nội bộ (`users.role`); khách không đăng nhập nên không có ở đây.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Manager,
    Staff,
    Kitchen,
}

impl Role {
    /// Giá trị lạ trả `None` → luôn bị từ chối.
    pub fn parse(value: &str) -> Option<Role> {
        match value {
            "owner" => Some(Role::Owner),
            "manager" => Some(Role::Manager),
            "staff" => Some(Role::Staff),
            "kitchen" => Some(Role::Kitchen),
            _ => None,
        }
    }
}

/// Nhóm vai trò dùng chung theo bảng phân quyền (docs/nghiep-vu.md mục 2).
/// Chỉ Owner: cài đặt chuỗi, menu chung, duyệt món riêng.
pub const OWNER: &[Role] = &[Role::Owner];
/// Quản lý: Owner + Manager (giá chi nhánh, bàn & QR, nhân viên, báo cáo, tải ảnh).
pub const MANAGEMENT: &[Role] = &[Role::Owner, Role::Manager];
/// Phục vụ: Owner + Manager + Staff (xác nhận đơn, phục vụ, đóng bàn).
pub const SERVICE: &[Role] = &[Role::Owner, Role::Manager, Role::Staff];
/// Bếp: Owner + Manager + Kitchen (màn bếp theo trạm).
pub const KITCHEN: &[Role] = &[Role::Owner, Role::Manager, Role::Kitchen];
/// Mọi vai trò nội bộ đã đăng nhập.
pub const STAFF_ANY: &[Role] = &[Role::Owner, Role::Manager, Role::Staff, Role::Kitchen];

/// Vai trò `role` (chuỗi trong DB) có nằm trong danh sách được phép không.
pub fn allows(role: &str, allowed: &[Role]) -> bool {
    Role::parse(role).is_some_and(|role| allowed.contains(&role))
}

/// Middleware: chỉ cho qua người đã đăng nhập có vai trò trong `allowed`.
#[middleware]
pub async fn require_roles(
    auth: Auth<User>,
    request: Request,
    next: Next,
    allowed: &'static [Role],
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    if !allows(&user.role, allowed) {
        return Err(ApiError::forbidden("Bạn không có quyền thực hiện thao tác này."));
    }

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_phan_quyen_theo_nhom() {
        let cases: [(&[Role], [bool; 4]); 5] = [
            (OWNER, [true, false, false, false]),
            (MANAGEMENT, [true, true, false, false]),
            (SERVICE, [true, true, true, false]),
            (KITCHEN, [true, true, false, true]),
            (STAFF_ANY, [true, true, true, true]),
        ];

        for (group, expected) in cases {
            for (role, want) in ["owner", "manager", "staff", "kitchen"].into_iter().zip(expected) {
                assert_eq!(allows(role, group), want, "{role} trong {group:?}");
            }
        }
    }

    #[test]
    fn vai_tro_la_luon_bi_tu_choi() {
        for role in ["", "admin", "Owner", "guest"] {
            assert!(!allows(role, STAFF_ANY), "{role}");
        }
    }
}
