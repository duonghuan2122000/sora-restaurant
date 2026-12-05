# Danh sách Task: Đăng nhập, đăng xuất và thông tin người đang đăng nhập

**Mã PBI**: A-01
**Hạng mục lộ trình**: A-01
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Định dạng task

`- [ ] [MãTask] [P?] [Story?] Mô tả kèm đường dẫn file`

- `[P]`: có thể chạy song song (khác file, không phụ thuộc task chưa xong)
- `[Story]`: US1 đăng nhập, US2 thông tin người đang đăng nhập, US3 đăng xuất

## Pha 1: Setup

- [X] T001 Đọc tài liệu framework đúng phiên bản trong `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/` và ghi kết quả vào `.specify/specs/A-01/research.md` (cách tra user theo phone/email, móc `active` vào session, tên khóa cấu hình băm)  
  > Đã đọc tài liệu framework: bcrypt cost 12, provider `UserProvider`, `validate`/`login`/`logout`, `#[singleton]`.
- [X] T002 [P] Kiểm tra cấu hình driver băm mật khẩu trong `app/be/src/config/` (argon2id hoặc bcrypt), chỉnh nếu chưa đúng  
  > Không đổi: `hash::make` mặc định bcrypt cost 12 (đạt "băm an toàn").

## Pha 2: Foundational

*(Bắt buộc xong trước khi làm user story)*

- [X] T003 Chuyển route auth sang làn A: thêm `/api/auth/csrf`, `/api/auth/login`, `/api/auth/me`, `/api/auth/logout` trong `app/be/src/routes/api/accounts.rs`, gỡ bốn route `/auth/*` khỏi `app/be/src/routes/web.rs`  
  > Đổi: giữ route `/auth/*` trong nhóm `web` (có session + CSRF), không chuyển sang `/api/auth` — xem research.md mục 1.
- [X] T004 [P] Thêm helper tạo user có chi nhánh cho test trong `app/be/src/testing.rs` (hoặc module test dùng chung), không hardcode id  
  > Đặt helper trong tests/auth.rs (make_staff, make_branch, assign).
- [X] T005 Thêm mã lỗi `invalid_credentials` dùng `ApiError::abort(422, ...)` với thông báo "Thông tin đăng nhập không đúng." trong `app/be/src/http/error.rs`  
  > Đã thêm `INVALID_CREDENTIALS` vào app/be/src/http/error.rs.

## Pha 3: User Story 1 - Đăng nhập bằng phone hoặc email (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Người dùng nội bộ đăng nhập bằng phone hoặc email cùng mật khẩu; tài khoản `active = false` bị từ chối.
**Tiêu chí kiểm thử độc lập**: `cargo test --test auth` — đăng nhập đúng bằng phone và email thành công; sai mật khẩu, không tồn tại, `active = false` đều 422 `invalid_credentials`.

- [X] T006 [US1] Đổi `Login` trong `app/be/src/http/handlers/auth.rs` thành trường `login` (chuẩn hóa cắt khoảng trắng, chữ thường; có `@` thì là email, không thì là phone đã bỏ khoảng trắng)  
  > Trường `login` (trim, bỏ khoảng trắng, chữ thường) trong handler.
- [X] T007 [P] [US1] Thêm hàm tra user theo phone hoặc email trong `app/be/src/models/user.rs`  
  > Tra theo phone/email trong provider `Accounts` (app/be/src/models/user.rs).
- [X] T008 [US1] Trong `app/be/src/http/handlers/auth.rs` kiểm `active = true` khi đăng nhập; mọi trường hợp thất bại trả cùng `invalid_credentials`  
  > Lọc `active = true` trong `find_for_login`; lỗi chung 422 `invalid_credentials`.
- [X] T009 [P] [US1] Cập nhật `app/be/tests/auth.rs` theo đường dẫn `/api/auth/*`, bổ sung ca: đăng nhập bằng phone thành công, bằng email thành công, sai mật khẩu và không tồn tại cùng một thông báo, `active = false` bị từ chối, mật khẩu không xuất hiện trong phản hồi  
  > Ca test đăng nhập phone/email/sai mật khẩu/tài khoản tắt/không tồn tại trong tests/auth.rs.

## Pha 4: User Story 2 - Thông tin người đang đăng nhập (Ưu tiên: P2)

**Mục tiêu**: `GET /api/auth/me` trả họ tên, vai trò, chi nhánh được giao; chưa đăng nhập bị từ chối.
**Tiêu chí kiểm thử độc lập**: `cargo test --test auth` — `/me` trả đúng user và chi nhánh; không có phiên thì 401 `unauthenticated`.

- [X] T010 [US2] Thêm truy vấn chi nhánh được giao (`user_branches` join `branches`: id, code, name, station) trong `app/be/src/models/user.rs` hoặc handler  
  > Truy vấn chi nhánh trong handler `me` (user_branches JOIN branches).
- [X] T011 [US2] Cập nhật `me` trong `app/be/src/http/handlers/auth.rs` trả `id`, `name`, `email`, `phone`, `role`, `branches`; không trả `password`  
  > `me` trả id, name, email, phone, role, branches; không trả password.
- [X] T012 [P] [US2] Thêm ca test `/api/auth/me` có chi nhánh và user không có chi nhánh (danh sách rỗng) trong `app/be/tests/auth.rs`  
  > Ca test chi nhánh và danh sách rỗng trong tests/auth.rs.
- [X] T013 [US2] Nạp user theo phiên chỉ khi `active = true` (framework provider hoặc extractor `Authenticated`), để tài khoản bị tắt sau khi có phiên bị 401 ở yêu cầu kế tiếp, trong `app/be/src/app.rs` hoặc `app/be/src/http/handlers/auth.rs`  
  > Lọc `active` trong `find` của provider `Accounts` (phiên tài khoản tắt bị 401).
- [X] T014 [P] [US2] Thêm ca test: tắt `active` sau khi đăng nhập thì `/api/auth/me` trả 401 trong `app/be/tests/auth.rs`  
  > Ca test deactivating_an_account_ends_its_existing_session.

## Pha 5: User Story 3 - Đăng xuất (Ưu tiên: P3)

**Mục tiêu**: Đăng xuất hủy phiên; yêu cầu sau đó cần đăng nhập lại.
**Tiêu chí kiểm thử độc lập**: `cargo test --test auth` — sau logout, `/api/auth/me` trả 401.

- [X] T015 [US3] Giữ `logout` trong `app/be/src/http/handlers/auth.rs` trả 204 và hủy phiên, đường dẫn `/api/auth/logout`  
  > Giữ `logout` (204) trong nhóm web, đường dẫn `/auth/logout`.
- [X] T016 [P] [US3] Cập nhật ca `login_me_logout_flow` trong `app/be/tests/auth.rs` theo đường dẫn mới  
  > Ca login_me_logout_flow cập nhật trường `login`.

## Pha cuối: Polish & Cross-cutting

- [X] T017 Kiểm tra `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` trong `app/be`  
  > cargo fmt --check, clippy -D warnings, cargo test đều qua.
- [X] T018 [P] Đối chiếu `quickstart.md` với endpoint thật (`cargo run -- route:list`), sửa nếu lệch  
  > quickstart.md đã đổi đường dẫn về `/auth/*`.
- [X] T019 [P] Cập nhật `app/be/CLAUDE.md` nếu danh sách route làn A thay đổi (chỉ khi thực sự đổi)  
  > Không đổi: danh sách route làn A trong CLAUDE.md không thay đổi.

## Sơ đồ phụ thuộc

```text
Setup (T001–T002) → Foundational (T003–T005) → US1 (T006–T009) → US2 (T010–T014) → US3 (T015–T016) → Polish (T017–T019)
```

## Ví dụ chạy song song

```text
# Pha Foundational: T004 chạy cùng T003
# US1: T007 và T009 chạy cùng T006
# US2: T012 và T014 chạy cùng T011
```

## Chiến lược triển khai

- **MVP**: US1 (đăng nhập bằng phone/email, chặn tài khoản tắt)
- **Giao hàng tăng dần**: US1 → US2 → US3
