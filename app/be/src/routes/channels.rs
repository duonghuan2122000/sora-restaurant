use laravel::auth::Auth;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::http::middleware::branches::branch_access;
use crate::http::middleware::roles::{self, KITCHEN, SERVICE};
use crate::models::User;

/// Kênh private/presence và quyền nghe, phục vụ tại POST /broadcasting/auth.
/// Kênh dự kiến (xem docs/yeu-cau-phi-chuc-nang.md): branch.{id}.service, branch.{id}.kitchen, user.{id}.
pub fn routes(channel: &mut Channels) {
    // Kênh thử N-05 (tạm, gỡ khi RT-04/RT-05 thay hẳn bằng sự kiện nghiệp vụ thật):
    // `Authenticated<User>` tự trả 403 cho khách.
    channel.private("spike.private", spike_private);
    channel.private("spike.denied", spike_denied);

    // RT-01: chỉ Owner/Manager/Staff được giao chi nhánh {id} nghe được đơn/lượt gọi chi nhánh đó.
    channel.private("branch.{id}.service", branch_service);
    // RT-01: chỉ Owner/Manager/Kitchen được giao chi nhánh {id} nghe được việc bếp của chi nhánh đó.
    channel.private("branch.{id}.kitchen", branch_kitchen);
    // RT-02: kênh cá nhân, chỉ chính chủ tài khoản `{id}` nghe được (thông báo duyệt món...).
    channel.private("user.{id}", user_channel);
}

async fn user_channel(Params(user_id): Params<i64>, auth: Auth<User>) -> laravel::Result<bool> {
    Ok(auth.user().await?.is_some_and(|user| user.id == user_id))
}

async fn spike_private(_user: Authenticated<User>) -> bool {
    true
}

async fn spike_denied(_user: Authenticated<User>) -> bool {
    false
}

async fn branch_service(Params(branch_id): Params<i64>, auth: Auth<User>) -> laravel::Result<bool> {
    authorize_branch_channel(branch_id, auth, SERVICE).await
}

async fn branch_kitchen(Params(branch_id): Params<i64>, auth: Auth<User>) -> laravel::Result<bool> {
    authorize_branch_channel(branch_id, auth, KITCHEN).await
}

/// Cho qua khi đã đăng nhập, vai trò nằm trong `allowed_roles`, và được giao chi nhánh `branch_id` (A-05).
/// Không phân biệt 403 (không được giao) và 404 (chi nhánh không tồn tại) — cả hai đều từ chối (`false`).
async fn authorize_branch_channel(
    branch_id: i64,
    auth: Auth<User>,
    allowed_roles: &'static [roles::Role],
) -> laravel::Result<bool> {
    let Some(user) = auth.user().await? else {
        return Ok(false);
    };

    if !roles::allows(&user.role, allowed_roles) {
        return Ok(false);
    }

    // Chỉ coi 403 (không được giao)/404 (Owner, chi nhánh không tồn tại) là bị từ chối; lỗi kỹ
    // thuật khác (DB, v.v.) phải lan ra ngoài, không được nuốt thành "bị từ chối" âm thầm.
    match branch_access(&user, branch_id).await {
        Ok(()) => Ok(true),
        Err(error) if matches!(error.status().as_u16(), 403 | 404) => Ok(false),
        Err(error) => Err(error),
    }
}
