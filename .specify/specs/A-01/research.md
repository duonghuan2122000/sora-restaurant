# Nghiên cứu: A-01 — Đăng nhập, đăng xuất, thông tin người đang đăng nhập

**Mã PBI**: A-01

## Hiện trạng cần xử lý

Spike N-01 đã có `POST /auth/login`, `GET /auth/me`, `POST /auth/logout`, `GET /auth/csrf` trong `app/be/src/routes/web.rs`, dùng session cookie (`auth.session::<model::Users<User>>()` ở `app/be/src/app.rs`). Hiện tại:

- Đăng nhập chỉ nhận `email` (`Login` trong `app/be/src/http/handlers/auth.rs`), chưa nhận số điện thoại.
- Không kiểm `active`.
- Sai thông tin trả 422 qua `auth.attempt`, chưa dùng mã lỗi riêng.
- `/auth/me` trả thẳng `User`, chưa có danh sách chi nhánh.
- Route nằm ngoài `/api`, không theo quy ước làn A trong `routes/api/accounts.rs`.

## Quyết định 1 — Giữ route auth ở nhóm `web` (`/auth/*`)

- **Quyết định**: Giữ 4 route `/auth/*` trong `app/be/src/routes/web.rs`, không chuyển sang `/api/auth`.
- **Lý do**: Session cookie và CSRF chỉ có ở nhóm `web` (`routes/web.rs` ghi rõ); nhóm `api` không có session nên đăng nhập sẽ hỏng nếu chuyển. CORS đã cho phép `auth/*`.
- **Phương án khác**: Chuyển sang `/api/auth` như bản nháp ban đầu — bỏ vì phá session. Ghi chú: bản plan ban đầu đã sai điểm này, được phát hiện khi implement.

## Quyết định 2 — Đăng nhập bằng phone hoặc email

- **Quyết định**: Trường `login` (chuỗi) đã chuẩn hóa (cắt khoảng trắng, chữ thường); nếu có `@` tra theo `email`, không thì tra theo `phone` (đã bỏ khoảng trắng).
- **Lý do**: `docs/nghiep-vu.md` mục 2: đăng nhập bằng số điện thoại hoặc email.
- **Phương án khác**: Hai trường `phone` và `email` riêng — bỏ vì FE phải chọn trước, không cần thiết cho MVP.
- **Chưa rõ**: `auth.attempt` của framework có nhận trường tùy chọn hoặc cần tự tra user rồi kiểm mật khẩu. Sẽ đọc `laravel-rust-0.1.6/docs/` khi implement; nếu framework chỉ tra một cột thì tự tra user rồi gọi kiểm băm mật khẩu của framework.

## Quyết định 3 — Thông báo lỗi chung và chặn tài khoản vô hiệu

- **Quyết định**: Sai mật khẩu, tài khoản không tồn tại và `active = false` đều trả cùng mã `invalid_credentials`, HTTP 422, thông báo "Thông tin đăng nhập không đúng.".
- **Lý do**: spec FR-003, FR-004; không lộ tài khoản có tồn tại hay không.
- **Phương án khác**: Trả 403 riêng cho tài khoản bị khóa — bỏ vì lộ thông tin tài khoản.

## Quyết định 4 — Provider tùy biến `Accounts`

- **Quyết định**: Thay `model::Users<User>` bằng provider `Accounts` (app/be/src/models/user.rs) implement `UserProvider`. `find_for_login` tra theo phone (nếu không có `@`) hoặc email, chỉ lấy `active = true`; `find` cũng chỉ lấy `active = true`, nên phiên của tài khoản bị tắt bị đăng xuất ở yêu cầu kế tiếp (401).
- **Lý do**: Framework gọi `find_for_login` trong `validate` và `find` trên mỗi yêu cầu (tài liệu `authentication.md`, trait `UserProvider`). `validate` dùng `hash::check_login`, nên tài khoản không tồn tại vẫn tốn thời gian như sai mật khẩu.
- **Đã xác nhận**: `attempt` chỉ tra một cột `#[auth(username)]`, nên không dùng được cho phone hoặc email; dùng `auth.validate` + `auth.login` thay thế.
- **Đăng ký**: `#[singleton]` trong cùng file (theo `container.md`).

## Quyết định 5 — `/me` trả chi nhánh được giao

- **Quyết định**: `GET /api/auth/me` trả `id`, `name`, `email`, `phone`, `role`, `branches: [{id, code, name, station}]`, lấy từ `user_branches` join `branches`. Không trả `password` và `remember_token`.
- **Lý do**: FR-006.

## Quyết định 6 — Băm mật khẩu

- **Quyết định**: Dùng bcrypt cost 12 mặc định của framework (`hashing.md`, biến `BCRYPT_ROUNDS`); không đổi cấu hình.
- **Lý do**: đạt FR-002 (băm an toàn). Spec ghi argon2/bcrypt; framework chỉ có bcrypt, nên chọn bcrypt.

## Phụ thuộc đã thỏa

- N-01 (spike auth session, cookie + CSRF) ✅.
- N-09 (users có `phone`, `role`, `active`; `user_branches`) ✅.
