//! Quy tắc nhóm tùy chọn và lựa chọn (C-09): tên, ngưỡng chọn, giá cộng thêm.

pub const NAME_MAX: usize = 60;

/// Tên hợp lệ: 1–60 ký tự sau khi bỏ khoảng trắng đầu/cuối.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên là bắt buộc."),
        n if n > NAME_MAX => Err("Tên tối đa 60 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Ngưỡng chọn hợp lệ: cả hai không âm, `min_select <= max_select`.
/// `min_select = 0` nghĩa là không bắt buộc chọn; `min_select >= 1` là bắt buộc.
pub fn clean_bounds(min_select: i64, max_select: i64) -> Result<(i64, i64), (&'static str, &'static str)> {
    if min_select < 0 {
        return Err(("min_select", "Số lượng chọn tối thiểu không được âm."));
    }
    if max_select < 0 {
        return Err(("max_select", "Số lượng chọn tối đa không được âm."));
    }
    if min_select > max_select {
        return Err(("max_select", "Số lượng chọn tối đa phải lớn hơn hoặc bằng tối thiểu."));
    }
    Ok((min_select, max_select))
}

/// Giá cộng thêm hợp lệ: số nguyên VNĐ, không âm.
pub fn clean_price_delta(price_delta: i64) -> Result<i64, &'static str> {
    if price_delta < 0 {
        return Err("Giá cộng thêm không được âm.");
    }
    Ok(price_delta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_hop_le_1_den_60_ky_tu() {
        assert_eq!(clean_name("  Mức đường ").unwrap(), "Mức đường");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"a".repeat(61)).is_err());
        assert!(clean_name(&"a".repeat(60)).is_ok());
    }

    #[test]
    fn nguong_chon_hop_le() {
        assert_eq!(clean_bounds(0, 3).unwrap(), (0, 3));
        assert_eq!(clean_bounds(1, 1).unwrap(), (1, 1));
        assert_eq!(clean_bounds(2, 1).unwrap_err().0, "max_select");
        assert_eq!(clean_bounds(-1, 1).unwrap_err().0, "min_select");
        assert_eq!(clean_bounds(0, -1).unwrap_err().0, "max_select");
    }

    #[test]
    fn gia_cong_them_khong_am() {
        assert_eq!(clean_price_delta(0).unwrap(), 0);
        assert_eq!(clean_price_delta(5000).unwrap(), 5000);
        assert!(clean_price_delta(-1).is_err());
    }
}
