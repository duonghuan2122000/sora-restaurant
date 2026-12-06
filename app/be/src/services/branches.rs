//! Quy tắc chi nhánh (B-03): mã an toàn cho URL, tên, địa chỉ, số điện thoại.

pub const CODE_MIN: usize = 3;
pub const CODE_MAX: usize = 50;
pub const NAME_MAX: usize = 100;
pub const ADDRESS_MAX: usize = 255;
pub const KITCHEN_ALERT_MIN: i64 = 1;
pub const KITCHEN_ALERT_MAX: i64 = 240;

/// Mã hợp lệ: 3–50 ký tự, chỉ `a-z`, `0-9`, `-`; không bắt đầu/kết thúc bằng `-`, không có `--`.
pub fn clean_code(code: &str) -> Result<String, &'static str> {
    let code = code.trim();
    let len = code.chars().count();
    if len == 0 {
        return Err("Mã chi nhánh là bắt buộc.");
    }
    if !(CODE_MIN..=CODE_MAX).contains(&len) {
        return Err("Mã chi nhánh phải từ 3 đến 50 ký tự.");
    }
    let chars_ok = code
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !chars_ok || code.starts_with('-') || code.ends_with('-') || code.contains("--") {
        return Err("Mã chi nhánh chỉ gồm chữ thường không dấu, số và dấu gạch ngang (ví dụ sora-q1).");
    }
    Ok(code.to_owned())
}

pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên chi nhánh là bắt buộc."),
        n if n > NAME_MAX => Err("Tên chi nhánh tối đa 100 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Rỗng hoặc chỉ khoảng trắng → `None` (xóa giá trị).
pub fn clean_address(address: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(address) = address.map(str::trim).filter(|a| !a.is_empty()) else {
        return Ok(None);
    };
    if address.chars().count() > ADDRESS_MAX {
        return Err("Địa chỉ tối đa 255 ký tự.");
    }
    Ok(Some(address.to_owned()))
}

/// Rỗng → `None`; còn lại là `+` tùy chọn rồi 8–15 chữ số (cho phép khoảng trắng, chấm, gạch ngang phân tách).
pub fn clean_phone(phone: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(phone) = phone.map(str::trim).filter(|p| !p.is_empty()) else {
        return Ok(None);
    };
    let (plus, rest) = match phone.strip_prefix('+') {
        Some(rest) => ("+", rest),
        None => ("", phone),
    };
    let separators_ok = rest.chars().all(|c| c.is_ascii_digit() || matches!(c, ' ' | '.' | '-'));
    let digits: String = rest.chars().filter(char::is_ascii_digit).collect();
    if !separators_ok || !(8..=15).contains(&digits.len()) {
        return Err("Số điện thoại phải gồm 8–15 chữ số.");
    }
    Ok(Some(format!("{plus}{digits}")))
}

/// Ngưỡng cảnh báo bếp (B-07): số nguyên 1–240 phút.
pub fn clean_kitchen_alert_minutes(value: &serde_json::Value) -> Result<i64, &'static str> {
    let Some(n) = value.as_i64() else {
        return Err("Ngưỡng cảnh báo bếp phải là số nguyên.");
    };
    if !(KITCHEN_ALERT_MIN..=KITCHEN_ALERT_MAX).contains(&n) {
        return Err("Ngưỡng cảnh báo bếp phải từ 1 đến 240 phút.");
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_hop_le_va_khong_hop_le() {
        for ok in ["sora-q1", "abc", "a1-b2-c3"] {
            assert!(clean_code(ok).is_ok(), "{ok}");
        }
        assert_eq!(clean_code("  sora-q1 ").unwrap(), "sora-q1");
        for bad in [
            "", "ab", "Sora-Q1", "sora q1", "sora/q1", "-sora", "sora-", "so--ra", "sora_q1", "quận-1", "a?b",
        ] {
            assert!(clean_code(bad).is_err(), "{bad}");
        }
        assert!(clean_code(&"a".repeat(50)).is_ok());
        assert!(clean_code(&"a".repeat(51)).is_err());
    }

    #[test]
    fn ten_dia_chi_dien_thoai() {
        assert!(clean_name("  ").is_err());
        assert!(clean_name(&"x".repeat(101)).is_err());
        assert_eq!(clean_name(" Sora Q1 ").unwrap(), "Sora Q1");
        assert_eq!(clean_address(Some("  ")).unwrap(), None);
        assert!(clean_address(Some(&"x".repeat(256))).is_err());
        assert_eq!(clean_phone(None).unwrap(), None);
        assert_eq!(
            clean_phone(Some("0901 234 567")).unwrap().as_deref(),
            Some("0901234567")
        );
        assert_eq!(
            clean_phone(Some("+84 901-234-567")).unwrap().as_deref(),
            Some("+84901234567")
        );
        for bad in ["123", "abc12345678", "1234567890123456", "09012345a7"] {
            assert!(clean_phone(Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn nguong_canh_bao_bep() {
        use serde_json::json;
        assert_eq!(clean_kitchen_alert_minutes(&json!(15)).unwrap(), 15);
        assert_eq!(clean_kitchen_alert_minutes(&json!(1)).unwrap(), 1);
        assert_eq!(clean_kitchen_alert_minutes(&json!(240)).unwrap(), 240);
        for bad in [json!(0), json!(-1), json!(241), json!("20"), json!(null), json!(20.5)] {
            assert!(clean_kitchen_alert_minutes(&bad).is_err(), "{bad}");
        }
    }
}
