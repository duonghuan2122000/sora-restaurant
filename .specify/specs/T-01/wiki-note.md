# Ghi chú wiki — T-01

- Đã thêm test `expired_session_is_rejected` và rà soát lại test có sẵn
  `deactivating_an_account_ends_its_existing_session` trong `app/be/tests/auth.rs`.
- File code chính: `app/be/tests/auth.rs` (chỉ thêm test, không sửa logic nghiệp vụ).
- Quyết định mới: dùng `app.travel(121.minutes())` (có sẵn trong
  `laravel::testing::prelude`, dùng `laravel::time::ToSpan`) để giả lập
  `SESSION_LIFETIME` mặc định (120 phút) hết hạn thay vì thao tác trực tiếp lên
  bảng DB session — vì môi trường test dùng `SESSION_DRIVER=memory`
  (`app/be/src/testing.rs`), không có bảng session để xóa.
- Test hồi quy tài khoản bị khóa giữa phiên (A-09) đã có sẵn từ trước, không
  cần viết thêm — chỉ xác nhận lại vẫn pass.
- Bằng chứng: `.specify/specs/T-01/evidence/cargo-test-auth.log` (13 test
  pass), `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings`
  đều qua, `cargo test` toàn bộ app/be pass (có 1 lần flaky không liên quan ở
  `revenue_report.rs::khong_n_cong_1_khi_tang_so_chi_nhanh`, pass lại ngay lần
  chạy sau, không do thay đổi của T-01).
- Trang wiki nên cập nhật: trang về kiểm thử BE (testing/BE) — bổ sung pattern
  `app.travel(...)` để giả lập hết hạn session trong test, làm ví dụ tham
  chiếu cho các hạng mục test khác (T-02...).
