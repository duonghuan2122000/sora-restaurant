---
title: Đăng nhập, đăng xuất và phiên
date: 2026-12-05
tags: [cong-nghe, auth, phien, a-01, a-02, a-03, a-06]
sources: [.specify/specs/A-01/spec.md, .specify/specs/A-01/research.md, .specify/specs/A-01/plan.md, app/be/src/models/user.rs, app/be/src/http/handlers/auth.rs, app/be/src/app.rs, app/be/src/http/error.rs, app/be/tests/auth.rs, .specify/specs/A-02/spec.md, .specify/specs/A-02/research.md, app/be/tests/auth_throttle.rs]
---

# Đăng nhập, đăng xuất và phiên

Cách backend xác thực người dùng nội bộ (owner, manager, staff, kitchen) — hạng mục A-01. Khách không đăng nhập, không thuộc page này. Vai trò và quyền: [[vai-tro-va-quyen]]; kiến trúc chung: [[kien-truc-cong-nghe]].

## Cơ chế

- **Phiên cookie**, không dùng token: session + CSRF của nhóm `web` (đã chốt ở N-01). Vì vậy route `/auth/*` nằm trong `routes/web.rs`, không chuyển sang `/api/*`: nhóm `api` không có session. Đây là điểm bản nháp plan A-01 sai và đã được sửa khi implement.
- **Đăng nhập**: một trường `login` nhận số điện thoại hoặc email (có `@` thì tra theo email). Chuẩn hóa: cắt khoảng trắng, chữ thường. Mật khẩu là kiểu `Password` (quá dài bị từ chối ở validation).
- **Provider `Accounts`** (`src/models/user.rs`) thay cho `model::Users<User>`: framework chỉ tra một cột email hoặc `#[auth(username)]` nên không đủ cho phone hoặc email. Provider lọc `active = true` ở cả `find_for_login` (đăng nhập) và `find` (mỗi yêu cầu có phiên).
- **Kiểm mật khẩu** qua `auth.validate` + `auth.login`. `validate` dùng `hash::check_login`, nên tài khoản không tồn tại vẫn tốn thời gian như sai mật khẩu.
- **Đăng xuất** hủy phiên (204). Sau đó `/auth/me` trả 401.
- **Me** trả `id`, `name`, `email`, `phone`, `role`, `branches` (mã, tên, trạm bếp) từ `user_branches` join `branches`. Không bao giờ trả mật khẩu hay remember token.

## Lỗi

- Sai mật khẩu, tài khoản không tồn tại, và tài khoản `active = false` đều trả **422** với `code = invalid_credentials`, thông báo "Thông tin đăng nhập không đúng.". Một thông báo chung để không lộ tài khoản có tồn tại.
- Chưa đăng nhập: 401 `unauthenticated` (quy ước N-12, xem [[kien-truc-cong-nghe]]).

## Giới hạn đăng nhập sai (A-02)

- Dùng `laravel::rate_limit` (`check` → `validate` → `hit` khi sai / `clear` khi đúng), theo mẫu "Throttling login attempts" của framework. Handler `login` nhận `ValidRequest<Login>` để lấy IP.
- Hai khóa: `login:<login đã chuẩn hóa>|<ip>` — `Limit::per(5, 15 phút)`; `login-ip:<ip>` — `Limit::per(20, 15 phút)`. Limit là token bucket: dùng hết lượt rồi được trả dần (cặp 1 lượt / 3 phút, IP 1 lượt / 45 giây), không phải cửa sổ cố định.
- Hết lượt → **429** `too_many_requests`, thông báo "Bạn đã thử quá nhiều lần, vui lòng thử lại sau N giây.", header `Retry-After` / `X-RateLimit-*`; chặn trước khi kiểm mật khẩu nên mật khẩu đúng cũng bị từ chối. Tài khoản không tồn tại bị đếm giống tài khoản thật; lỗi validate (thiếu trường) không bị đếm.
- `src/http/error.rs` chuẩn hóa mọi `TooManyAttempts` (dùng lại được cho rate limit gửi đơn / gọi nhân viên) và chép header rate-limit sang phản hồi chuẩn hóa.
- Bộ đếm ở cache store mặc định (`CACHE_STORE=memory`): mất khi khởi động lại, không chia sẻ giữa nhiều tiến trình — chạy nhiều bản thì đổi sang database/redis.
- Ngưỡng 5 / 20 / 15 phút là giả định tự chọn (docs chưa chốt), ghi ở `docs/yeu-cau-phi-chuc-nang.md` mục Bảo mật. 8 test trong `app/be/tests/auth_throttle.rs`; bằng chứng `.specify/specs/A-02/evidence/`.

## Băm mật khẩu

Bcrypt, cost 12 (mặc định framework, `BCRYPT_ROUNDS`). Lộ trình ghi "argon2/bcrypt"; chọn bcrypt vì framework có sẵn. Framework tự rehash khi tăng cost.

## Ngoài phạm vi A-01

Giới hạn số lần sai (A-02, đã xong — mục trên), màn hình đăng nhập và store phía FE (A-03), kiểm vai trò theo nhóm route (A-04, đã xong: [[kiem-vai-tro]]).

## Kiểm chứng

10 test trong `app/be/tests/auth.rs` trên MySQL, bằng chứng tại `.specify/specs/A-01/evidence/` (`testcase.md`, log test). Toàn bộ `cargo test` đều qua.

## Phía frontend (A-03)

- Phiên ở cookie của máy chủ; FE chỉ giữ `user` (name, email, phone, role, branches) trong store Pinia `auth` và khôi phục sau khi tải lại bằng `GET /auth/me` (`init()` chạy một lần).
- Màn `/login` nhận số điện thoại hoặc email (gửi trường `login`) và mật khẩu; lỗi `invalid_credentials` hiện thông báo chung.
- Guard route (`router/guard.ts`): `/admin`, `/kds` yêu cầu đăng nhập; `redirect` chỉ nhận đường dẫn nội bộ; đăng nhập xong bếp vào `/kds`, vai trò khác vào `/admin`. Trang khách `/m` không cần đăng nhập.
- 401 ở yêu cầu thường (không phải `/auth/*`) xóa store và đưa về `/login`. Đăng xuất luôn xóa store, kể cả khi máy chủ lỗi.
- Nguồn: `.specify/specs/A-03/`.

## Chọn chi nhánh làm việc (A-06)

- Store `auth` thêm `branchId` (lưu `sessionStorage` khóa `sora-work-branch`, xóa khi `clear()` và khi đăng nhập mới nên mỗi lần đăng nhập chọn lại), `currentBranch`, `needsBranch`, `selectBranch(id)` (bỏ qua id không được giao).
- Một chi nhánh: tự chọn. Nhiều chi nhánh: guard chuyển route `requiresAuth` sang `/chon-chi-nhanh?redirect=…` đến khi chọn xong. Không có chi nhánh: màn chọn báo "chưa được giao chi nhánh" kèm đăng xuất. Chủ chuỗi (owner) không bị bắt buộc chọn vì không có bản ghi `user_branches` (tự chọn, ghi ở spec).
- `BranchSwitcher.vue` trên thanh trên admin và KDS: một chi nhánh hiện tên, nhiều chi nhánh là `<select>` đổi ngay. Chỉ FE, không thêm API; máy chủ vẫn kiểm chi nhánh ([[kiem-chi-nhanh]]). Nguồn: `.specify/specs/A-06/`.
- **Lỗi phát hiện ở B-10 (chưa sửa)**: **L2** `POST /auth/login` không trả `branches`; store `login()` gán `user` từ response và `ready=true` nên manager/staff/kitchen bị `/chon-chi-nhanh` báo "chưa được giao chi nhánh" tới khi tải lại trang. Ghi ở `.specify/specs/B-10/evidence/loi-phat-hien.md`.
