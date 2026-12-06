//! Xóa cache menu khách sau mỗi yêu cầu ghi thành công (E-11). Gắn vào nhóm route đổi menu/ghi đè.
use laravel::http::{Next, Request, Response, middleware};

use crate::services::menu_cache;

#[middleware]
pub async fn bump_menu_cache(request: Request, next: Next) -> laravel::Result<Response> {
    let writes = !request.method().is_safe();
    let response = next.run(request).await;
    if writes && response.status().is_success() {
        menu_cache::bump().await?;
    }
    Ok(response)
}
