//! Thông tin thương hiệu (B-01): đọc công khai, chỉ Owner sửa. Luôn chỉ có một bản ghi `brand_settings`.

use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

#[derive(Serialize, db::FromRow)]
pub struct Brand {
    name: Option<String>,
    logo_url: Option<String>,
    cover_url: Option<String>,
    brand_color: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateBrand {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(500))]
    logo_url: Option<String>,
    #[validate(max_length(500))]
    cover_url: Option<String>,
    brand_color: Option<String>,
}

/// Chuỗi rỗng hoặc chỉ khoảng trắng của trường tùy chọn nghĩa là xóa giá trị.
fn blank_to_none(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

async fn current() -> laravel::Result<Brand> {
    let brand = db::query!("SELECT name, logo_url, cover_url, brand_color FROM brand_settings ORDER BY id LIMIT 1")
        .select_one_as::<Brand>()
        .await?;
    Ok(brand.unwrap_or(Brand {
        name: None,
        logo_url: None,
        cover_url: None,
        brand_color: None,
    }))
}

/// GET /api/brand — công khai, chưa có bản ghi thì các trường trống.
pub async fn show() -> laravel::Result<Json<Brand>> {
    Ok(Json(current().await?))
}

/// PUT /brand — Owner thay toàn bộ thông tin thương hiệu.
pub async fn update(form: Valid<UpdateBrand>) -> laravel::Result<Json<Brand>> {
    let name = form.name.trim().to_owned();
    let logo_url = blank_to_none(form.logo_url.clone());
    let cover_url = blank_to_none(form.cover_url.clone());
    let brand_color = blank_to_none(form.brand_color.clone());

    let mut errors = InvalidInput::new();
    if name.is_empty() {
        errors = errors.with("name", "Tên thương hiệu không được để trống.");
    }
    if brand_color.as_deref().is_some_and(|c| !is_hex_color(c)) {
        errors = errors.with("brand_color", "Màu chủ đạo phải có dạng #RRGGBB.");
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }

    let existing = db::query!("SELECT id FROM brand_settings ORDER BY id LIMIT 1")
        .select_one()
        .await?;
    match existing {
        Some(row) => {
            let id: i64 = row.try_get("id")?;
            db::query!(
                "UPDATE brand_settings SET name = {name}, logo_url = {logo_url}, cover_url = {cover_url}, \
                 brand_color = {brand_color}, updated_at = NOW() WHERE id = {id}"
            )
            .update()
            .await?;
        }
        None => {
            db::query!(
                "INSERT INTO brand_settings (name, logo_url, cover_url, brand_color, created_at, updated_at) \
                 VALUES ({name}, {logo_url}, {cover_url}, {brand_color}, NOW(), NOW())"
            )
            .insert()
            .await?;
        }
    }

    Ok(Json(current().await?))
}
