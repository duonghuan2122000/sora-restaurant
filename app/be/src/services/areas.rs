//! Quy tắc khu vực của chi nhánh (D-01): kiểm tên, kiểm danh sách thứ tự và điều kiện xóa.
use crate::http::error::ApiError;

pub const NAME_MAX: usize = 60;

/// Tên hợp lệ: 1–60 ký tự sau khi bỏ khoảng trắng đầu/cuối.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên khu vực là bắt buộc."),
        n if n > NAME_MAX => Err("Tên khu vực tối đa 60 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Khóa so sánh trùng tên: chữ thường.
pub fn name_key(name: &str) -> String {
    name.to_lowercase()
}

/// Số bàn đang thuộc khu vực.
pub async fn count_tables(area_id: i64) -> laravel::Result<i64> {
    let count = laravel::db::query!("SELECT COUNT(*) FROM tables WHERE area_id = {area_id}")
        .scalar::<i64>()
        .await?;
    Ok(count.unwrap_or(0))
}

/// Khu vực còn bàn thì không được xóa.
pub fn ensure_deletable(table_count: i64) -> laravel::Result<()> {
    if table_count > 0 {
        return Err(ApiError::abort(
            409,
            "area_not_empty",
            "Khu vực còn bàn, hãy chuyển hoặc xóa bàn trước khi xóa khu vực.",
        ));
    }
    Ok(())
}

/// Danh sách thứ tự mới phải gồm đúng các khu vực hiện có của chi nhánh, mỗi khu vực một lần.
pub fn check_order(ids: &[i64], existing: &[i64]) -> Result<(), &'static str> {
    let mut sent = ids.to_vec();
    sent.sort_unstable();
    if sent.windows(2).any(|w| w[0] == w[1]) {
        return Err("Danh sách có khu vực bị lặp.");
    }
    let mut have = existing.to_vec();
    have.sort_unstable();
    if sent != have {
        return Err("Danh sách phải gồm đúng tất cả khu vực của chi nhánh.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_hop_le_1_den_60_ky_tu() {
        assert_eq!(clean_name("  Tầng 1 ").unwrap(), "Tầng 1");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"a".repeat(61)).is_err());
        assert!(clean_name(&"a".repeat(60)).is_ok());
    }

    #[test]
    fn khoa_ten_la_chu_thuong() {
        assert_eq!(name_key("Sân Vườn"), "sân vườn");
    }

    #[test]
    fn con_ban_thi_khong_xoa_duoc() {
        assert!(ensure_deletable(0).is_ok());
        assert_eq!(ensure_deletable(2).unwrap_err().status().as_u16(), 409);
    }

    #[test]
    fn danh_sach_thu_tu_phai_du_va_khong_lap() {
        assert!(check_order(&[3, 1, 2], &[1, 2, 3]).is_ok());
        assert!(check_order(&[], &[]).is_ok());
        assert!(check_order(&[1, 2], &[1, 2, 3]).is_err());
        assert!(check_order(&[1, 2, 3, 4], &[1, 2, 3]).is_err());
        assert!(check_order(&[1, 1, 2], &[1, 2, 3]).is_err());
        assert!(check_order(&[1, 2, 9], &[1, 2, 3]).is_err());
    }
}
