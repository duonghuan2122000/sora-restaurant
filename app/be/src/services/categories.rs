//! Quy tắc danh mục menu (C-01): kiểm tên, khung giờ và điều kiện xóa.
use laravel::db;

use crate::http::error::ApiError;

pub const NAME_MAX: usize = 60;

/// Tên hợp lệ: 1–60 ký tự sau khi bỏ khoảng trắng đầu/cuối.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên danh mục là bắt buộc."),
        n if n > NAME_MAX => Err("Tên danh mục tối đa 60 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Khóa so sánh trùng tên: chữ thường.
pub fn name_key(name: &str) -> String {
    name.to_lowercase()
}

/// Giờ dạng `HH:MM` (00:00–23:59).
pub fn parse_time(value: &str) -> Option<String> {
    let (h, m) = value.split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}

/// Khung giờ: đủ hai đầu hoặc không có; hai đầu khác nhau (bắt đầu > kết thúc là qua nửa đêm).
pub fn clean_window(
    from: Option<&str>,
    to: Option<&str>,
) -> Result<Option<(String, String)>, (&'static str, &'static str)> {
    match (from, to) {
        (None, None) => Ok(None),
        (Some(_), None) => Err(("time_to", "Cần nhập cả giờ kết thúc.")),
        (None, Some(_)) => Err(("time_from", "Cần nhập cả giờ bắt đầu.")),
        (Some(f), Some(t)) => {
            let from = parse_time(f).ok_or(("time_from", "Giờ bắt đầu không hợp lệ (HH:MM)."))?;
            let to = parse_time(t).ok_or(("time_to", "Giờ kết thúc không hợp lệ (HH:MM)."))?;
            if from == to {
                return Err(("time_to", "Giờ kết thúc phải khác giờ bắt đầu."));
            }
            Ok(Some((from, to)))
        }
    }
}

/// Số món (chưa xóa) trong danh mục, đếm từ bảng `menu_items` (C-03).
pub async fn count_items(category_id: i64) -> laravel::Result<i64> {
    crate::services::menu_items::count_in_category(category_id).await
}

/// Danh mục còn món thì không được xóa.
pub fn ensure_deletable(item_count: i64) -> laravel::Result<()> {
    if item_count > 0 {
        return Err(ApiError::abort(
            409,
            "category_not_empty",
            "Danh mục còn món, hãy chuyển hoặc xóa món trước khi xóa danh mục.",
        ));
    }
    Ok(())
}

/// Có danh mục chưa xóa nào khác (trừ `except_id`) trùng tên không.
pub async fn name_taken(name: &str, except_id: Option<i64>) -> laravel::Result<bool> {
    let key = name_key(name);
    let except = except_id.unwrap_or(0);
    let count = db::query!(
        "SELECT COUNT(*) FROM categories WHERE name_key = {key} AND deleted_at IS NULL AND branch_id IS NULL AND id <> {except}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(count > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_hop_le_1_den_60_ky_tu() {
        assert_eq!(clean_name("  Bữa sáng ").unwrap(), "Bữa sáng");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"a".repeat(61)).is_err());
        assert!(clean_name(&"a".repeat(60)).is_ok());
    }

    #[test]
    fn gio_hop_le() {
        assert_eq!(parse_time("06:00").as_deref(), Some("06:00"));
        for bad in ["6:00", "24:00", "10:60", "ab:cd", "10-00", ""] {
            assert!(parse_time(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn khung_gio() {
        assert_eq!(clean_window(None, None), Ok(None));
        assert_eq!(
            clean_window(Some("06:00"), Some("10:00")),
            Ok(Some(("06:00".into(), "10:00".into())))
        );
        assert!(clean_window(Some("18:00"), Some("02:00")).is_ok());
        assert_eq!(clean_window(Some("06:00"), None).unwrap_err().0, "time_to");
        assert_eq!(clean_window(None, Some("06:00")).unwrap_err().0, "time_from");
        assert!(clean_window(Some("06:00"), Some("06:00")).is_err());
        assert_eq!(clean_window(Some("x"), Some("06:00")).unwrap_err().0, "time_from");
    }

    #[test]
    fn con_mon_thi_khong_xoa_duoc() {
        assert!(ensure_deletable(0).is_ok());
        let err = ensure_deletable(3).unwrap_err();
        assert_eq!(err.status().as_u16(), 409);
    }
}
