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

/// Số bàn tối đa trong một lô tạo hàng loạt (D-04).
pub const BULK_MAX: usize = 50;

/// Kiểm cả lô tên bàn (D-04): trả về tên đã làm sạch theo đúng thứ tự gửi lên,
/// hoặc thông báo lỗi nêu rõ tên nào lỗi/trùng (trùng cả trong chính lô, không phân biệt hoa thường).
pub fn check_bulk_names(raw: &[String]) -> Result<Vec<String>, String> {
    if raw.is_empty() {
        return Err("Danh sách tên bàn không được rỗng.".to_owned());
    }
    if raw.len() > BULK_MAX {
        return Err(format!("Mỗi lần tạo tối đa {BULK_MAX} bàn."));
    }
    let mut cleaned = Vec::with_capacity(raw.len());
    let mut invalid = Vec::new();
    for name in raw {
        match clean_name(name) {
            Ok(name) => cleaned.push(name),
            Err(_) => invalid.push(format!("\"{}\"", name.trim())),
        }
    }
    if !invalid.is_empty() {
        return Err(format!("Tên bàn không hợp lệ (1–30 ký tự): {}.", invalid.join(", ")));
    }
    // Báo tên ở lần xuất hiện đầu tiên, mỗi tên trùng một lần.
    let mut first_seen: std::collections::HashMap<String, &str> = std::collections::HashMap::new();
    let mut duplicated: Vec<&str> = Vec::new();
    for name in &cleaned {
        match first_seen.entry(name_key(name)) {
            std::collections::hash_map::Entry::Occupied(entry) => {
                let first: &str = entry.get();
                if !duplicated.contains(&first) {
                    duplicated.push(first);
                }
            }
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(name.as_str());
            }
        }
    }
    if !duplicated.is_empty() {
        return Err(format!("Tên bàn bị trùng trong lô: {}.", duplicated.join(", ")));
    }
    Ok(cleaned)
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
    fn lo_ten_hop_le_giu_thu_tu() {
        let names = ["B01", " B02 ", "B03"].map(str::to_owned);
        assert_eq!(check_bulk_names(&names).unwrap(), vec!["B01", "B02", "B03"]);
    }

    #[test]
    fn lo_ten_loi_bao_ro_ten() {
        let rong: Vec<String> = vec![];
        assert!(check_bulk_names(&rong).is_err());
        let qua_nhieu: Vec<String> = (0..=BULK_MAX).map(|i| format!("B{i}")).collect();
        assert!(check_bulk_names(&qua_nhieu).is_err());
        let loi = check_bulk_names(&["B01".to_owned(), "  ".to_owned()]).unwrap_err();
        assert!(loi.contains("\"\""), "{loi}");
    }

    #[test]
    fn lo_ten_trung_trong_lo_bao_ro_ten() {
        let names = ["B01", "b01", "B02", "B02"].map(str::to_owned);
        let loi = check_bulk_names(&names).unwrap_err();
        assert!(loi.contains("B01") && loi.contains("B02"), "{loi}");
    }

    #[test]
    fn token_du_dai_va_khong_trung() {
        let (a, b) = (new_token(), new_token());
        assert!(a.len() >= 12);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }
}
