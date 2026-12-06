//! Quy tắc phiên bàn của khách (F-02): sinh mã phiên ngẫu nhiên.
use laravel::str;

/// Mã phiên dài 24 ký tự chữ-số ngẫu nhiên (cùng độ dài với token QR của bàn, D-03).
pub const TOKEN_LEN: usize = 24;

pub fn new_token() -> String {
    str::random(TOKEN_LEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_du_dai_va_khong_trung() {
        let (a, b) = (new_token(), new_token());
        assert!(a.len() >= 12);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }
}
