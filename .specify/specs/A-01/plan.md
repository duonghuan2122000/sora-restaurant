# Kế hoạch triển khai: Đăng nhập, đăng xuất và thông tin người đang đăng nhập

**Mã PBI**: A-01
**Hạng mục lộ trình**: A-01
**Liên kết spec**: .specify/specs/A-01/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust 1.99 (`rust-toolchain.toml`) |
| Framework / Thư viện chính | Laravel for Rust `=0.1.6`, session cookie (`auth.session`) |
| Lưu trữ dữ liệu | MySQL: bảng `users`, `user_branches`, `branches` (đã có từ N-08, N-09) |
| Kiểm thử | `cargo test` với `.refresh_database()`, MySQL thật (N-06) |
| Nền tảng triển khai | API JSON, sau reverse proxy |
| Ràng buộc hiệu năng | Không đặc biệt; đăng nhập là thao tác thưa |
| Ràng buộc khác | Lỗi theo quy ước N-12; không tạo bảng trong test; không mật khẩu trong phản hồi/nhật ký |

Không còn `NEEDS CLARIFICATION`. Các điểm chưa rõ đã được xác nhận từ tài liệu crate (xem `research.md`).

## Kiểm tra theo hiến pháp dự án (trước thiết kế)

Không có `.specify/memory/constitution.md`. Đối chiếu `app/be/CLAUDE.md`:

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Route theo làn trong `routes/api/` | ⚠️ | Giữ `/auth/*` ở nhóm `web` vì cần session + CSRF; ngoại lệ có lý do |
| Lỗi JSON theo N-12 | ✅ | Dùng `ApiError::abort` với mã `invalid_credentials` |
| Migration trong `database/migrations/`, không tạo bảng trong test | ✅ | Không thêm migration |
| Test trên MySQL, không hardcode id | ✅ | Tạo user/chi nhánh qua helper |
| Tiền là số nguyên, giá server tính | — | Không liên quan |

## Giai đoạn 0 — Nghiên cứu

Xem `research.md`: 6 quyết định (chuyển route sang `/api/auth`, đăng nhập phone/email, lỗi chung, chặn `active`, `/me` có chi nhánh, băm mật khẩu).

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: không thêm bảng hay cột. Dùng `users`, `user_branches`, `branches` có sẵn.
- **Hợp đồng giao diện**: không tạo `contracts/`; API chi tiết ghi trong `quickstart.md`.
- **Kịch bản khởi động nhanh**: xem `quickstart.md`.

## Kiểm tra theo hiến pháp dự án (sau thiết kế)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Route theo làn | ⚠️ | Không đổi route; ngoại lệ được ghi trong research.md mục 1 |
| Lỗi theo N-12 | ✅ | Mã `invalid_credentials`, 422 |
| Không lộ tài khoản tồn tại | ✅ | Một thông báo chung cho ba trường hợp |

## Cấu trúc dự án dự kiến

```text
app/be/
  src/routes/web.rs                 không đổi (/auth/* ở nhóm web)
  src/app.rs                        auth.session::<Accounts>()
  src/models/user.rs                provider Accounts: find, find_for_login (phone|email, active)
  src/http/handlers/auth.rs         Login nhận login; validate + login; me có chi nhánh
  src/http/error.rs                 INVALID_CREDENTIALS
  tests/auth.rs                     ca phone, active=false, chi nhánh, lỗi chung, phiên tài khoản tắt
```

## Rủi ro & ngoại lệ có lý do

- **Đổi hành vi login**: trường `email` đổi thành `login`; FE chưa dùng (A-03 chưa làm), nên không vỡ luồng hiện có.
- **Phạm vi 3 giờ**: đã cắt A-02 (khóa đăng nhập sai) và A-03/A-04 ra ngoài.
