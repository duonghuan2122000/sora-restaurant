use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::http::error::{ApiError, INVALID_CREDENTIALS};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required)]
    login: String,
    #[validate(required)]
    password: Password,
}

#[derive(Serialize)]
pub struct Branch {
    id: i64,
    code: String,
    name: String,
    station: Option<String>,
}

#[derive(Serialize)]
pub struct Me {
    id: i64,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    role: String,
    branches: Vec<Branch>,
}

/// GET /auth/csrf — chỉ để trình duyệt nhận cookie session + XSRF-TOKEN.
pub async fn csrf() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// Mỗi cặp login + IP được sai 5 lần, mỗi IP 20 lần; lượt trả lại dần trong 15 phút (A-02).
fn login_limit() -> Limit {
    Limit::per(5, 15.minutes())
}

fn ip_limit() -> Limit {
    Limit::per(20, 15.minutes())
}

/// POST /auth/login — phone hoặc email + mật khẩu; sai hoặc tài khoản tắt đều trả 422 `invalid_credentials`,
/// sai quá nhiều lần trả 429 `too_many_requests` (kể cả khi mật khẩu đúng).
pub async fn login(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Json<Me>> {
    let login = form.login.trim().replace(' ', "").to_lowercase();
    let ip = form.request().ip();
    let login_key = format!("login:{login}|{ip}");
    let ip_key = format!("login-ip:{ip}");

    rate_limit::check(&login_key, login_limit()).await??;
    rate_limit::check(&ip_key, ip_limit()).await??;

    let Some(user) = auth.validate(&login, &form.password).await? else {
        rate_limit::hit(&login_key, login_limit()).await?;
        rate_limit::hit(&ip_key, ip_limit()).await?;
        return Err(ApiError::abort(
            422,
            INVALID_CREDENTIALS,
            "Thông tin đăng nhập không đúng.",
        ));
    };

    rate_limit::clear(&login_key).await?;
    auth.login(&user).await?;
    Ok(Json(with_branches(user).await?))
}

/// GET /auth/me — chưa đăng nhập → 401; kèm các chi nhánh được giao.
pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Me>> {
    Ok(Json(with_branches(user).await?))
}

/// Cùng một hình dạng cho `login` và `me`: FE dùng thẳng kết quả đăng nhập để chọn chi nhánh.
async fn with_branches(user: User) -> laravel::Result<Me> {
    let rows = db::query!(
        "SELECT b.id, b.code, b.name, ub.station FROM user_branches ub \
         JOIN branches b ON b.id = ub.branch_id WHERE ub.user_id = {user.id} ORDER BY b.id"
    )
    .select()
    .await?;

    let branches = rows
        .iter()
        .map(|row| {
            Ok(Branch {
                id: row.try_get("id")?,
                code: row.try_get("code")?,
                name: row.try_get("name")?,
                station: row.try_get("station")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(Me {
        id: user.id,
        name: user.name,
        email: user.email,
        phone: user.phone,
        role: user.role,
        branches,
    })
}

/// GET /auth/branches/{branch} — chi nhánh làm việc của người dùng (A-05); kiểm chi nhánh do `require_branch`.
pub async fn branch(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Branch>> {
    let Some(row) = db::query!(
        "SELECT b.id, b.code, b.name, ub.station FROM branches b \
         LEFT JOIN user_branches ub ON ub.branch_id = b.id AND ub.user_id = {user.id} WHERE b.id = {id}"
    )
    .select_one()
    .await?
    else {
        return Err(ApiError::not_found("Không tìm thấy chi nhánh."));
    };

    Ok(Json(Branch {
        id: row.try_get("id")?,
        code: row.try_get("code")?,
        name: row.try_get("name")?,
        station: row.try_get("station")?,
    }))
}

/// POST /auth/logout
pub async fn logout(auth: Auth<User>) -> laravel::Result<StatusCode> {
    auth.logout().await?;
    Ok(StatusCode::NO_CONTENT)
}
