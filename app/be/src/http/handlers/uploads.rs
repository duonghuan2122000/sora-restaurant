//! Tải ảnh lên (N-21): cấp URL tải lên tạm thẳng lên kho (Garage/S3) rồi xác nhận ảnh đã tải.
//! Sau khi kiểm tra, ảnh được cắt vuông và nén WebP ≤ 300 KB (N-22).

use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::storage;
use laravel::str;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::services::images;

/// Dung lượng tối đa của ảnh gốc: 5 MB.
pub const MAX_SIZE: u64 = 5 * 1024 * 1024;
/// Thời hạn của URL tải lên tạm (giây).
const EXPIRES_IN: u64 = 300;
const PURPOSES: [&str; 3] = ["logo", "cover", "item"];
const DISK: &str = "s3";
/// Cùng bucket, nhưng ký URL tải lên và dựng URL hiển thị bằng địa chỉ công khai cho trình duyệt.
const PUBLIC_DISK: &str = "s3_public";

#[laravel::input]
#[validate(anyone)]
pub struct PresignRequest {
    #[validate(required)]
    purpose: String,
    #[validate(required)]
    content_type: String,
    #[validate(required)]
    size: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct ConfirmRequest {
    #[validate(required)]
    key: String,
}

#[derive(Serialize)]
pub struct UploadTarget {
    url: String,
    method: String,
    headers: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct PresignResponse {
    key: String,
    upload: UploadTarget,
    expires_in: u64,
    max_size: u64,
}

#[derive(Serialize)]
pub struct ConfirmResponse {
    path: String,
    url: String,
    content_type: &'static str,
    size: u64,
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

/// Đuôi file tương ứng với loại ảnh được phép.
fn extension_for(content_type: &str) -> Option<&'static str> {
    match content_type {
        "image/jpeg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

/// Nhận dạng loại ảnh từ các byte đầu (không tin tên file hay loại khai báo).
fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// Key hợp lệ: `uploads/<mục đích>/<uuid>.<jpg|png|webp>` — chỉ chấp nhận key do hệ thống sinh.
fn valid_key(key: &str) -> bool {
    let mut parts = key.split('/');
    let (Some("uploads"), Some(purpose), Some(file), None) = (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let Some((name, ext)) = file.rsplit_once('.') else {
        return false;
    };
    PURPOSES.contains(&purpose)
        && ["jpg", "png", "webp"].contains(&ext)
        && name.len() == 36
        && name.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// POST /uploads/presign — kiểm tra loại/dung lượng khai báo, trả URL tải lên tạm 5 phút.
pub async fn presign(
    Authenticated(_user): Authenticated<crate::models::User>,
    form: Valid<PresignRequest>,
) -> laravel::Result<Json<PresignResponse>> {
    if !PURPOSES.contains(&form.purpose.as_str()) {
        return Err(invalid("purpose", "Mục đích phải là logo, cover hoặc item."));
    }
    let Some(ext) = extension_for(&form.content_type) else {
        return Err(invalid("content_type", "Chỉ chấp nhận ảnh JPG, PNG hoặc WebP."));
    };
    if form.size <= 0 || form.size as u64 > MAX_SIZE {
        return Err(invalid("size", "Ảnh phải có dung lượng từ 1 byte đến 5 MB."));
    }

    let key = format!("uploads/{}/{}.{}", form.purpose, str::uuid(), ext);
    let upload = storage::disk(PUBLIC_DISK)?
        .temporary_upload_url(&key, 5.minutes())
        .await?;
    let headers = upload
        .headers
        .iter()
        .filter_map(|(name, value)| Some((name.as_str().to_string(), value.to_str().ok()?.to_string())))
        .collect();

    Ok(Json(PresignResponse {
        key,
        upload: UploadTarget {
            url: upload.url.to_string(),
            method: upload.method.to_string(),
            headers,
        },
        expires_in: EXPIRES_IN,
        max_size: MAX_SIZE,
    }))
}

/// POST /uploads/confirm — kiểm tra file thực tế; file sai bị xóa khỏi kho.
pub async fn confirm(
    Authenticated(_user): Authenticated<crate::models::User>,
    form: Valid<ConfirmRequest>,
) -> laravel::Result<Json<ConfirmResponse>> {
    if !valid_key(&form.key) {
        return Err(invalid("key", "Định danh ảnh không hợp lệ."));
    }
    let disk = storage::disk(DISK)?;
    if !disk.exists(&form.key).await? {
        return Err(crate::http::error::ApiError::not_found("Chưa thấy ảnh được tải lên."));
    }

    let size = disk.size(&form.key).await?;
    if size == 0 || size > MAX_SIZE {
        disk.delete(&form.key).await?;
        return Err(invalid("key", "Ảnh phải có dung lượng từ 1 byte đến 5 MB."));
    }

    let bytes = disk.get_with_limit(&form.key, MAX_SIZE).await?;
    let ext = form.key.rsplit('.').next().unwrap_or_default();
    let detected = sniff(&bytes).filter(|kind| extension_for(kind) == Some(ext));
    let Some(content_type) = detected else {
        disk.delete(&form.key).await?;
        return Err(invalid("key", "Nội dung file không phải ảnh JPG, PNG hoặc WebP."));
    };

    let Ok(processed) = images::normalize(&bytes) else {
        disk.delete(&form.key).await?;
        return Err(invalid("key", "Không đọc được ảnh, file có thể bị hỏng."));
    };
    let Some(webp) = processed else {
        return Ok(Json(ConfirmResponse {
            path: form.key.clone(),
            url: storage::disk(PUBLIC_DISK)?.url(&form.key).await?,
            content_type,
            size,
        }));
    };

    let (stem, _) = form.key.rsplit_once('.').unwrap_or((&form.key, ""));
    let path = format!("{stem}.webp");
    let size = webp.len() as u64;
    disk.put(&path, webp).await?;
    if path != form.key {
        disk.delete(&form.key).await?;
    }
    Ok(Json(ConfirmResponse {
        url: storage::disk(PUBLIC_DISK)?.url(&path).await?,
        path,
        content_type: "image/webp",
        size,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_dang_loai_anh_theo_byte_dau() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nxxxx"), Some("image/png"));
        assert_eq!(sniff(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(b"GIF89a"), None);
        assert_eq!(sniff(b"%PDF-1.7"), None);
    }

    #[test]
    fn chi_nhan_key_do_he_thong_sinh() {
        let uuid = "123e4567-e89b-42d3-a456-426614174000";
        assert!(valid_key(&format!("uploads/item/{uuid}.webp")));
        assert!(!valid_key(&format!("uploads/other/{uuid}.webp")));
        assert!(!valid_key(&format!("uploads/item/{uuid}.gif")));
        assert!(!valid_key(&format!("uploads/../{uuid}.png")));
        assert!(!valid_key(&format!("private/item/{uuid}.png")));
        assert!(!valid_key("uploads/item/x.png"));
    }
}
