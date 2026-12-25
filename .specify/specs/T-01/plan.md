# Kế hoạch triển khai: T-01

**Mã PBI**: T-01 — chế độ gọn (≤ 3 giờ, không có điểm `[CẦN LÀM RÕ]`)

## File sẽ thêm/sửa

- `app/be/tests/auth.rs` (sửa): thêm 2 test mới trong cùng file test đăng nhập hiện có.
  - Test "expired session" (FR-001, FR-003): đăng nhập → gọi `/auth/me` → 200; `app.travel(121.minutes())` để vượt `SESSION_LIFETIME` mặc định (120 phút, driver `memory`) → gọi lại `/auth/me` bằng cookie cũ → `assert_unauthorized()`.
  - Test hồi quy "tài khoản bị khóa giữa phiên" (FR-002): đã có sẵn `deactivating_an_account_ends_its_existing_session` (dòng ~202) — kiểm tra lại test này còn đúng tên/đúng hành vi A-09, không cần viết lại; chỉ cần `cargo test -p app --test auth` xác nhận pass.

## Quyết định kỹ thuật chính

- Dùng `app.travel(duration)` (có sẵn trong `laravel::testing::prelude`, dùng `ToSpan` cho `121.minutes()`) để giả lập hết hạn session không cần chờ thật — đúng pattern đã dùng ở `tests/auth_throttle.rs`.
- Không cần thao tác trực tiếp lên bảng DB sessions vì môi trường test dùng `SESSION_DRIVER=memory` (`app/be/src/testing.rs`): "xóa/làm hết hạn session trong DB" trong đặc tả được hiện thực bằng cách di chuyển đồng hồ ứng dụng qua khỏi `SESSION_LIFETIME`, tương đương làm session hết hạn trong store.
- Không sửa logic middleware/handler — chỉ thêm test.

## Điểm rủi ro / BR liên quan

- BR liên quan: A-02 (khóa đăng nhập sai), A-09 (khóa tài khoản) — không sửa, chỉ test hồi quy.
- Rủi ro: nếu `SESSION_LIFETIME` mặc định thay đổi trong tương lai, test vẫn đúng vì đọc từ cấu hình thực tế qua `travel` một khoảng vượt mốc hiện hành (121 phút > 120 phút mặc định); nếu cấu hình đổi, cần cập nhật số phút travel cho lớn hơn `SESSION_LIFETIME` mới.
