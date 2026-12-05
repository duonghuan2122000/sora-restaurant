//! Quy tắc bàn của chi nhánh (D-03): kiểm tên, số ghế và sinh token QR.
use laravel::str;

pub const NAME_MAX: usize = 30;
pub const SEATS_MAX: i64 = 100;
pub const DEFAULT_SEATS: i64 = 4;
/// Token QR dài 24 ký tự chữ-số ngẫu nhiên (yêu cầu tối thiểu 12).
pub const TOKEN_LEN: usize = 24;

/// Tên hợp lệ: 1–30 ký tự sau khi bỏ khoảng trắng đầu/cuối.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên bàn là bắt buộc."),
        n if n > NAME_MAX => Err("Tên bàn tối đa 30 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Khóa so sánh trùng tên: chữ thường.
pub fn name_key(name: &str) -> String {
    name.to_lowercase()
}

pub fn check_seats(seats: i64) -> Result<i64, &'static str> {
    if (1..=SEATS_MAX).contains(&seats) {
        Ok(seats)
    } else {
        Err("Số ghế phải từ 1 đến 100.")
    }
}

pub fn new_token() -> String {
    str::random(TOKEN_LEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_ban_1_den_30_ky_tu() {
        assert_eq!(clean_name(" B01 ").unwrap(), "B01");
        assert!(clean_name("  ").is_err());
        assert!(clean_name(&"a".repeat(31)).is_err());
        assert!(clean_name(&"a".repeat(30)).is_ok());
    }

    #[test]
    fn so_ghe_1_den_100() {
        assert!(check_seats(0).is_err());
        assert!(check_seats(1).is_ok());
        assert!(check_seats(100).is_ok());
        assert!(check_seats(101).is_err());
    }

    #[test]
    fn token_du_dai_va_khong_trung() {
        let (a, b) = (new_token(), new_token());
        assert!(a.len() >= 12);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }
}
