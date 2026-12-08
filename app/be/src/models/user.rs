use laravel::auth::{Authenticatable, RememberToken, UserProvider};
use laravel::container::singleton;
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

/// Người dùng nội bộ: vai trò `owner`/`manager`/`staff`/`kitchen`, đăng nhập bằng phone hoặc email.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    #[default]
    pub role: String,
    #[default]
    pub active: bool,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Chỉ tìm được tài khoản đang hoạt động: tài khoản tắt không đăng nhập được và bị đăng xuất ở yêu cầu kế tiếp.
pub struct Accounts;

#[singleton]
async fn accounts() -> laravel::Result<Accounts> {
    Ok(Accounts)
}

impl UserProvider for Accounts {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::id.eq(*id))
            .filter(User::active.eq(true))
            .first()
            .await
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<User>> {
        let by = if login.contains('@') {
            User::email.eq(Some(login.to_owned()))
        } else {
            User::phone.eq(Some(login.to_owned()))
        };

        User::query().filter(by).filter(User::active.eq(true)).first().await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let id = user.id;
        db::query!("UPDATE users SET password = {password} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let id = user.id;
        db::query!("UPDATE users SET remember_token = {token} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }
}
