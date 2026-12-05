use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

/// GET /auth/csrf — chỉ để trình duyệt nhận cookie session + XSRF-TOKEN.
pub async fn csrf() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// POST /auth/login — sai thông tin → 422.
pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Json<User>> {
    let user = auth.attempt(&form.email, &form.password).await?;
    Ok(Json(user))
}

/// GET /auth/me — chưa đăng nhập → 401.
pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

/// POST /auth/logout
pub async fn logout(auth: Auth<User>) -> laravel::Result<StatusCode> {
    auth.logout().await?;
    Ok(StatusCode::NO_CONTENT)
}
