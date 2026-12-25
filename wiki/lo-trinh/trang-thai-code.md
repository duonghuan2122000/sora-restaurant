---
title: Trạng thái code hiện tại
date: 2026-12-06
tags: [trang-thai, code, scaffold]
sources: [app/be, app/fe, .specify/specs/N-03/, .specify/specs/N-04/, .specify/specs/N-05/, .specify/specs/A-01/, .specify/specs/A-02/, .specify/specs/B-07/, .specify/specs/C-09/, .specify/specs/D-02/, .specify/specs/F-02/, .specify/specs/B-08/, .specify/specs/D-06/, .specify/specs/G-01/, .specify/specs/G-03/, .specify/specs/RT-01/, .specify/specs/RT-04/, .specify/specs/RT-05/, .specify/specs/RT-06/, .specify/specs/K-04/, .specify/specs/K-05/]
---

# Trạng thái code hiện tại

Page này đổi nhanh nhất trong wiki — cập nhật mỗi khi ingest tiến triển code mới (migration, endpoint, component). Đối chiếu với [[lo-trinh-trien-khai]].

## Backend (`app/be`) — tại 2026-12-05

Mới ở dạng **scaffold trần**, chưa có hạng mục nghiệp vụ nào:

```
app/be/
  Cargo.toml              laravel-rust =0.1.6, features database-mysql/s3/reverb
  rust-toolchain.toml     Rust 1.99
  build.rs                theo dõi database/migrations/
  src/
    main.rs, lib.rs, app.rs   configure(): with_migrations + with_routing (api + channels)
    events.rs               BroadcastSpikeQueued / BroadcastSpikeImmediate (spike N-03, kênh spike.reverb)
    config/
      cors.rs, database.rs, mod.rs
    http/
      handlers/health.rs      duy nhất 1 handler: GET /health
      handlers/mod.rs, middleware/mod.rs (rỗng), mod.rs
    routes/
      api.rs                  /health + gọi routes() của 14 module làn (N-07)
      api/                    accounts, brand, menu, tables, overrides, customer, orders,
                              service, kds, calls, reports, pricing, approvals — đều RỖNG;
                              realtime.rs có route thử N-03 (POST /api/realtime/spike/queued, /immediate, tạm)
      channels.rs             fn routes(_channel: &mut Channels) {}  — RỖNG, chưa ủy quyền kênh nào
      mod.rs
    testing.rs
  database/migrations/    users (N-01), jobs (N-03: bảng hàng đợi driver database),
                          brand_settings (N-08), branches (N-08),
                          alter users +phone/role/active, user_branches (N-09)
                          audit_logs (N-10, 000007)
  tests/api.rs, tests/broadcast_spike.rs (3 test dùng broadcast::fake, N-03)
  tests/brand_settings_and_branches.rs (4 test: cột đúng, mặc định chi nhánh, mã trùng bị từ chối, JSON giữ nguyên — N-08)
```

- Bảng nghiệp vụ đầu tiên trong [[mo-hinh-du-lieu]] đã thành migration: `brand_settings` và `branches` (N-08) — chỉ tạo bảng, chưa có API/màn hình (sẽ tới ở B-01, B-03, B-05). Các bảng khác của mục 8 vẫn chưa làm; chỉ có thêm `users` (N-01) và `jobs` (N-03, hạ tầng queue).
- `.refresh_database()` trong `src/testing.rs` đã bật (N-06): test chạy trên MySQL, mỗi test một DB sạch; cấu hình qua `.env.testing` (mẫu `.env.testing.example`), smoke test `tests/database.rs`.
- CI backend (N-19): `.github/workflows/be-ci.yml` ở gốc repo (workflow scaffold trong `app/be/.github` không chạy được nên đã chuyển); chạy fmt, clippy `-D warnings`, test với service `mysql:8` khi PR/push đụng `app/be/**`; test `brand_settings_and_branches` ban đầu lỗi trên MySQL thật (đọc tên cột qua `information_schema` phân biệt hoa/thường), đã sửa dùng `schema().has_columns()` cross-dialect.
- A-01 (đăng nhập / đăng xuất / me) xong: provider `Accounts` trong `src/models/user.rs` (tra theo phone hoặc email, chỉ tài khoản `active`), handler trong `src/http/handlers/auth.rs`, route `/auth/*` vẫn ở nhóm `web` (session + CSRF); mã lỗi `invalid_credentials` trong `src/http/error.rs`; `tests/auth.rs` 10 test. Chi tiết: [[dang-nhap-va-phien]].
- A-02 (giới hạn đăng nhập sai) xong: `rate_limit` trong `auth::login` (5 lần / login+IP, 20 lần / IP, trả dần trong 15 phút), 429 `too_many_requests` kèm `Retry-After` chuẩn hóa trong `src/http/error.rs`; `tests/auth_throttle.rs` 8 test. Chi tiết: [[dang-nhap-va-phien]].
- A-03 (FE đăng nhập) xong: `stores/auth.ts` (user, init, login, logout, clear), `router/guard.ts` + `router/auth.ts` (`/login`, `requiresAuth` cho `/admin` và `/kds`), `views/LoginView.vue`, `components/LogoutButton.vue`, `setUnauthorizedHandler` trong `lib/api.ts`; 97 test FE. Xem [[dang-nhap-va-phien]].
- A-06 (FE chọn chi nhánh) xong: `branchId`/`currentBranch`/`needsBranch`/`selectBranch` trong `stores/auth.ts`, route `/chon-chi-nhanh` (`router/branch.ts`, `views/BranchSelectView.vue`), guard chặn khi chưa chọn, `components/BranchSwitcher.vue` trên thanh trên admin và KDS; 106 test FE.
- A-04 (kiểm vai trò) xong: `src/http/middleware/roles.rs` (`require_roles`, nhóm `OWNER`/`MANAGEMENT`/`SERVICE`/`KITCHEN`/`STAFF_ANY`), áp `MANAGEMENT` cho `/uploads/*` trong `routes/web.rs`; `tests/roles.rs` 4 test. Chi tiết: [[kiem-vai-tro]].
- B-02 (màn thương hiệu) xong: `app/fe/src/views/admin/BrandView.vue`, `src/lib/brand.ts`, route `/admin/brand` (`meta.ownerOnly`; guard và `adminNav` lọc theo vai trò); test `brand.spec.ts`, `brand-view.spec.ts`. Chi tiết: [[api-thuong-hieu]].
- B-03 (API chi nhánh) xong: `handlers/branches.rs`, `services/branches.rs`, route `/branches` trong `routes/web.rs`; `tests/branches.rs` 7 test. Chi tiết: [[api-chi-nhanh]].
- B-05 (giờ mở cửa) xong: `services/opening_hours.rs` (`is_open`, `next_open`, `status`), `tests/opening_hours.rs` 12 test; chưa có route. Chi tiết: [[gio-mo-cua]].
- B-01 (API thương hiệu) xong: `src/http/handlers/brand.rs` (`show`, `update`), `GET /api/brand` công khai (`routes/api/brand.rs`), `PUT /brand` chỉ Owner (`routes/web.rs`); `tests/brand.rs` 6 test. Chi tiết: [[api-thuong-hieu]].
- A-05 (kiểm chi nhánh được giao) xong: `src/http/middleware/branches.rs` (`require_branch`, `branch_access`, `branch_scope`), route `GET /auth/branches/{branch}` trong `routes/web.rs`; `tests/branches_access.rs` 7 test. Chi tiết: [[kiem-chi-nhanh]].
- A-07 (API nhân viên) xong: `src/http/handlers/users.rs` (`index`, `store`, `update`), route `/users` trong `routes/web.rs`; `tests/staff_accounts.rs` 8 test. Chi tiết: [[api-nhan-vien]].
- A-11 (form tạo/sửa nhân viên, khóa, đặt lại mật khẩu) xong: `StaffFormDialog.vue`, `StaffConfirmDialog.vue`, `StaffPasswordDialog.vue`, mở rộng `lib/staff.ts`; test `staff.spec.ts`, `staff-form.spec.ts`, `staff-actions.spec.ts` (FE 157 test qua). Chi tiết: [[api-nhan-vien]].
- A-10 (màn danh sách nhân viên) xong: `app/fe/src/views/admin/StaffListView.vue`, `src/lib/staff.ts`, route `/admin/staff` (`meta.managementOnly`); test `staff.spec.ts`, `staff-view.spec.ts`. Chi tiết: [[api-nhan-vien]].
- A-08 xong: `users.rs` thêm `stations`, `validate_kitchen` (Kitchen 1 chi nhánh + trạm `kitchen|bar|counter`); `tests/staff_accounts.rs` 11 test. Chi tiết: [[api-nhan-vien]].
- A-09 (khóa/mở tài khoản, đặt lại mật khẩu) xong: `deactivate`, `activate`, `reset_password` trong `src/http/handlers/users.rs`, 3 route `/users/{user}/...` trong `routes/web.rs`; `tests/staff_status.rs` 6 test. Chi tiết: [[api-nhan-vien]].
- D-01 (khu vực) xong: migration `areas`, `services/areas.rs`, `handlers/areas.rs`, route `/branches/{branch}/areas` (Owner + Manager, `require_branch`) trong `routes/web.rs`; `tests/areas.rs` 7 test. `count_tables` còn trả 0 — D-03 phải nối bảng `tables`. Chi tiết: [[api-khu-vuc]].
- C-01 (danh mục menu) xong: migration `categories`, `services/categories.rs`, `handlers/categories.rs`, route `/menu/categories` (Owner) trong `routes/web.rs`; `tests/categories.rs` 5 test. Chi tiết: [[danh-muc-menu]].
- C-03 (món ăn menu chung) xong: migration `menu_items` (000009), `services/menu_items.rs`, `count_items` nối bảng thật, `tests/menu_items.rs` 5 test. Chi tiết: [[mon-an-menu]].
- Tương ứng: N-06, N-08 xong; N-07 xong (route module theo làn); N-09 xong (users mở rộng + user_branches, `tests/users_and_user_branches.rs` 5 test); N-10 xong (migration `audit_logs` + hàm `audit::record` dùng chung, `src/audit.rs`, `tests/audit_logs.rs` 5 test); N-11 xong (seeder mẫu: 1 `brand_settings`, 2 chi nhánh `sora-q1`/`sora-q3`, 4 user `owner|manager|staff|kitchen@sora.test` mật khẩu mẫu `password`, `database/seeders/`, `tests/seeders.rs` 3 test, idempotent — `cargo run -- migrate:fresh --seed` đã kiểm chứng thật trên MariaDB cục bộ). N-12 (quy ước lỗi JSON) xong: `src/http/error.rs`, `tests/errors.rs`. N-13 (FE đọc lỗi) xong: `ApiError` có `code`/`errors` trong `app/fe/src/lib/api.ts`, `useFormErrors` (`src/lib/formErrors.ts`), `components/FieldError.vue`; test `api-error.spec.ts`, `form-errors.spec.ts`. N-21 (API cấp URL tải ảnh + xác nhận) xong: `src/http/handlers/uploads.rs`, route `/uploads/presign` và `/uploads/confirm` trong `web.rs`, `tests/uploads.rs` (8 test); N-22 (nén WebP ≤ 300 KB, cắt vuông) xong: `src/services/images.rs`, nối vào `confirm`; xem [[luu-tru-file]]. N-23 (component tải ảnh) xong: `app/fe/src/components/ImageUploader.vue`, `src/lib/imageUpload.ts`, test `image-upload.spec.ts`, `image-uploader.spec.ts`; đã gắn vào màn thương hiệu (B-02); còn C-08 (ảnh món).
- Migration của framework (`laravel-rust` 0.1.6) tiến-only, không có `migrate:rollback`; "hoàn tác" kiểm bằng `migrate:fresh` (drop toàn bộ + chạy lại) — ghi chú cho hạng mục migration sau này.

## Frontend (`app/fe`) — tại 2026-12-05

Scaffold `create-vue` + shadcn-vue mặc định, mới thêm 1 component UI:

```
.github/workflows/fe.yml  CI frontend (N-20): oxlint, eslint, build, vitest trên mỗi PR đụng app/fe
app/fe/
  components.json          style new-york, màu neutral, icon lucide
  src/
    App.vue, main.ts
    layouts/CustomerLayout.vue  route cha của /m: đầu trang cố định (logo, thương hiệu, dòng phụ, ThemeToggle compact), vùng nội dung cuộn, thanh dưới cố định (N-16 xong); layouts/useCustomerShell.ts + components/customer/CustomerFooter.vue (Teleport defer) để màn hình con đặt subtitle/nút thanh dưới
    layouts/KdsLayout.vue   layout KDS toàn màn hình, nền tối ép bằng class `dark`, chữ lớn; route /kds là con của layout (N-18 xong)
    router/index.ts         ghép route từ customer.ts (/m), admin.ts (/admin), kds.ts (/kds) + 3 route spike tạm (/spike/auth, /spike/echo, /spike/echo-private) + NotFound (N-15 xong); view tạm ở views/placeholder/; lib/theme.ts + components/ThemeToggle.vue (sáng/tối/theo hệ thống, lưu localStorage `sora-theme`); AdminLayout (components/admin/AdminLayout.vue, lib/admin-nav.ts) bọc route con /admin: thanh bên cố định từ 768px, drawer trên điện thoại (N-17 xong)
    lib/
      api.ts                 gọi backend qua VITE_API_URL
      echo.ts                 Laravel Echo + pusher-js, broadcaster reverb, createEcho() (N-04) + channelAuthorizer cho kênh private (N-05)
      utils.ts
      format.ts               formatVnd/formatTime/formatDate/formatDateTime/formatTimeRange/formatSellFrom, múi giờ Asia/Ho_Chi_Minh, rỗng → "—" (N-14)
    components/ui/button/    DUY NHẤT 1 component shadcn-vue đã thêm: Button
    views/HomeView.vue       view mặc định của create-vue, chưa phải màn nghiệp vụ
    views/AuthSpikeView.vue  spike N-01 (đăng nhập cookie session), tạm, sẽ gỡ
    views/EchoSpikeView.vue  spike N-04 (Echo nhận sự kiện kênh spike.reverb của N-03), tạm, sẽ gỡ
    views/PrivateEchoSpikeView.vue  spike N-05 (kênh private spike.private/spike.denied), tạm, sẽ gỡ
    __tests__/utils.spec.ts, auth.spec.ts, echo.spec.ts
```

- Chưa có layout khách/quản trị/KDS (N-16, N-17, N-18).
- Chưa có type nào trong `src/types/` (quy ước lộ trình: mỗi làn 1 file type, vd `menu.ts`, `order.ts`).
- Chưa có store Pinia nghiệp vụ nào.

## Đối chiếu lộ trình
N-05 đã xong: BE có kênh thử `spike.private`/`spike.denied` (`routes/channels.rs`), sự kiện `BroadcastSpikePrivate`, route `POST /api/realtime/spike/private`, test `tests/broadcast_auth.rs`; xem [[thoi-gian-thuc]].
N-01 (spike xác thực cookie session) đã xong. Code mới: BE có bảng `users` tối thiểu (migration `2026_12_05_000001_create_users_table`), model `User` (`src/models/user.rs`), session guard trong `src/app.rs`, `src/routes/web.rs` + `src/http/handlers/auth.rs` (`/auth/csrf`, `/auth/login`, `/auth/me`, `/auth/logout`), CORS thêm `auth/*`, `tests/auth.rs` (4 test), `refresh_database` bật trong `testing.rs`; FE có `lib/api.ts` (`web()`, XSRF), `stores/auth.ts`, `views/AuthSpikeView.vue` (route `/spike/auth`), `__tests__/auth.spec.ts`. Bảng `users` sẽ được N-09 mở rộng. N-03 (spike Reverb + queue, 2026-12-05) cũng đã xong: driver queue `database`, migration `jobs`, sự kiện và route thử; kiểm chứng thật với Reverb local (xem [[thoi-gian-thuc]]). N-04 (Echo trên Vue, 2026-12-05) đã xong: FE kết nối Echo qua `createEcho()`, nhận event kênh `spike.reverb` của N-03 trong `EchoSpikeView.vue` (route `/spike/echo`), chốt quy tắc `.listen('.TênEvent', ...)` (dấu `.` ở đầu, xem [[thoi-gian-thuc]]). Việc kế tiếp: N-05 (`POST /broadcasting/auth`) và migration N-08…N-11.

## Batch 2026-12-06: B-07, C-09, D-02, F-02

- **B-07** xong: cột `branches.kitchen_alert_minutes` (mặc định 15, 1–240); `GET`/`PUT /branches/{id}/settings` (`handlers/branch_settings.rs`, Owner sửa/Manager xem) quản lý `ordering_enabled`, `auto_confirm`, `kitchen_alert_minutes`; FE nút "Vận hành" trên `/admin/branches` (`BranchSettingsDialog.vue`). Chi tiết: [[api-chi-nhanh]].
- **C-09** xong: migration `option_groups`, `options` (`services/option_groups.rs`, `handlers/option_groups.rs`), route `/menu/option-groups...` đăng ký trong `routes/web.rs` (không phải `routes/api/menu.rs` — xem ghi chú routing). Chi tiết: [[nhom-tuy-chon]].
- **D-02** xong: `AreaListView.vue` + `AreaFormDialog.vue`, route `/admin/areas`; sắp thứ tự bằng nút lên/xuống. Chi tiết: [[api-khu-vuc]].
- **F-02** xong: `POST /api/customer/scan/{token}` (`handlers/customer_sessions.rs`, `services/table_sessions.rs`, route `routes/api/customer.rs`), chống trùng phiên bằng `SELECT ... FOR UPDATE`. Chi tiết: [[quet-qr-mo-phien]].

## Batch 2026-12-06 (2): B-08, D-06, G-01, RT-01

- **B-08** xong: `POST /branches/{branch}/pause` và `/reopen` (Owner-only, dùng lại cột `branches.status`), chặn 409 nếu còn `table_sessions` mở (BR-16). Chi tiết: [[api-chi-nhanh]].
- **D-06** xong: `POST /branches/{branch}/tables/{id}/rotate-qr` (Owner/Manager), sinh `qr_token` mới, token cũ hết hiệu lực ngay. Chi tiết: [[ban-va-qr]].
- **G-01** xong: migration `service_requests` + `POST /api/customer/sessions/{token}/service-requests` (call_staff/need_item/other), chặn trùng loại + chống spam 30s + rate limit chung. Trang mới: [[goi-nhan-vien]].
- **RT-01** xong: ủy quyền thật 2 kênh `branch.{id}.service`, `branch.{id}.kitchen` trong `channels.rs` (thay kênh thử N-05). Chi tiết: [[thoi-gian-thuc]].

## Batch 2026-12-06 (3): C-06, D-05, H-01

- **C-06** xong (FE): màn chỉ đọc `/admin/menu/items` (Owner), lọc danh mục/trạng thái/tìm tên qua `GET /menu/items` của C-05; `lib/menuItems.ts`, `views/admin/MenuItemListView.vue`. Chi tiết: [[mon-an-menu]]. Còn thiếu: ảnh giao diện thật (T009), test riêng chặn vai trò trên route.
- **D-05** xong (FE): màn `/admin/tables` nhóm bàn theo khu vực, hộp thoại tạo hàng loạt gọi `POST /branches/{id}/tables/bulk` (D-04); chặn dãy ngược/trên 50 bàn ở giao diện. Chi tiết: [[ban-va-qr]].
- **H-01** xong (BE): migration `order_batches` (`..._000040`) và `order_items` (`..._000041`), model `OrderBatch`/`OrderItem`; mốc thời gian từng trạng thái món là cột riêng trên `order_items`, không có bảng lịch sử. Chi tiết: [[mo-hinh-du-lieu]].

## Batch 2026-12-06 (4): C-11, E-05, F-03

- **C-11** xong (BE): migration `item_option_groups` + 4 API Owner gắn/bỏ/sắp/liệt kê nhóm tùy chọn của món (`handlers/item_option_groups.rs`, route trong `routes/web.rs`); test `tests/item_option_groups.rs`. Chi tiết: [[nhom-tuy-chon]].
- **E-05** xong (BE): cột `sold_out` trên `branch_item_overrides` (migration `..._000050`), `GET /branches/{branch}/sold-out`, `PUT /branches/{branch}/sold-out/{item}` (`handlers/branch_item_sold_out.rs`); Owner/Manager/Staff/Kitchen trong chi nhánh được giao, audit `branch_item.sold_out`. Chi tiết: [[menu-va-da-chi-nhanh]], [[mo-hinh-du-lieu]]. E-10 sẽ dùng `sold_out` khi tính menu hiệu lực.
- **F-03** xong (FE): `stores/customerSession.ts`, `views/customer/ScanView.vue`, route `/m/t/:token`; phiên lưu `sessionStorage` khóa `sora-customer-session`; 3 mã lỗi F-02 có thông báo riêng, `network_error` có nút thử lại. Chi tiết: [[quet-qr-mo-phien]].
- Lưu ý: toolchain 1.99 thiếu rustfmt/clippy trong sandbox, fmt kiểm bằng rustfmt stable, clippy do CI. Chờ merge PR #80, #81, #82.

## Batch 2026-12-06 (5): C-10, E-02, E-11

- **C-10** xong (FE, PR #95): `/admin/menu/option-groups` (Owner) quản lý nhóm tùy chọn + lựa chọn qua API C-09 (`lib/optionGroups.ts`, `OptionGroupListView.vue`, `OptionFormDialog.vue`); sắp xếp bằng nút lên/xuống, hết hàng là cờ chung.
- **E-02** xong (FE, PR #94): `/admin/menu/branch` (Owner/Manager) công tắc bật/tắt bán món tại chi nhánh hiện tại (`lib/branchMenu.ts`, `BranchMenuView.vue`); món chưa có ghi đè = đang bán; chưa thử với BE thật.
- **E-11** xong (BE, PR #96): `GET /api/customer/sessions/{token}/menu` (404 `invalid_session_token`, 409 `session_closed`); JSON `{categories:[{id,name,items:[{id,category_id,name,price,compare_price,station,sold_out}]}]}`; cache khóa `menu:{version}:{branch}` TTL 1 giờ, middleware `bump_menu_cache` tăng `menu:version` sau mọi ghi menu/ghi đè (xóa cache mọi chi nhánh). Chưa có khung giờ, tùy chọn, ảnh. Test chạy local với cache store `memory`; store `database` dùng cú pháp MySQL 8 nên cần CI (mysql:8) xác nhận.

## Liên quan
[[lo-trinh-trien-khai]] · [[kien-truc-cong-nghe]] · [[mo-hinh-du-lieu]] · [[thoi-gian-thuc]] (nay có 2 kênh ủy quyền thật — RT-01) · [[api-chi-nhanh]] · [[nhom-tuy-chon]] · [[api-khu-vuc]] · [[quet-qr-mo-phien]] · [[goi-nhan-vien]]
- B-04 (màn danh sách + form chi nhánh) xong: `app/fe/src/views/admin/BranchListView.vue`, `components/admin/BranchFormDialog.vue`, `lib/branches.ts`, route `/admin/branches` (Owner/Manager xem, chỉ Owner thêm/sửa); FE 182 test qua. Chi tiết: [[api-chi-nhanh]].
- A-14 (bằng chứng giao diện chọn chi nhánh trên BE thật) xong: ảnh ở `.specify/specs/A-06/evidence/`; ghi nhận lỗi L1 (seeder thiếu `users.created_at` → đăng nhập 500), L2 (thanh trên admin vỡ ở 390/820 px), L3 (nút đăng xuất chỉ có icon) ở `.specify/specs/A-14/evidence/loi-phat-hien.md`, chưa có hạng mục sửa.
- A-13 xong (PR #53 chờ merge): bộ đếm khóa đăng nhập chuyển sang cache `database` (bảng `cache`, `cache_locks`); chủ dự án đã xác nhận giữ ngưỡng 5 lần (tài khoản + IP) / 20 lần (IP) trong 15 phút.
- A-12 xong (PR #51): test `app/be/tests/session_revoke.rs` chứng minh khóa/đặt lại mật khẩu thu hồi mọi phiên của đúng người đó (cơ chế sẵn có của guard session, không đổi code chạy); chạy trên DB cục bộ và CI (fmt, clippy, test qua). Giới hạn: khóa rồi mở khóa trước khi phiên cũ gửi yêu cầu nào thì phiên đó còn dùng được.
- B-06 (giờ mở cửa theo thứ + ngày nghỉ) xong (PR #59): BE `GET/PUT /branches/{id}/hours` (`services/branch_hours.rs`; chỉ Owner sửa, Manager xem, ghi nhật ký `branch.hours.update`; tối đa 4 ca/ngày không chồng nhau, `holidays` tối đa 400, lỗi 422 khóa phẳng `opening_hours.mon`/`holidays`; không có migration) và FE hộp thoại "Giờ mở cửa" (`BranchHoursDialog.vue`, `lib/branchHours.ts`). Chi tiết: [[api-chi-nhanh]], [[gio-mo-cua]].
- C-02 (màn danh mục) xong (PR #56): `/admin/menu/categories` chỉ Owner; danh sách cả danh mục ẩn, thêm/sửa trong hộp thoại, ẩn/hiện nhanh, xóa có xác nhận (409 `category_not_empty` có thông báo riêng); kéo thả sắp thứ tự để C-14. Chi tiết: [[danh-muc-menu]].
- C-04 (API tạo/sửa món + validate) xong (PR #57): `POST /menu/items`, `GET|PUT /menu/items/{id}` chỉ Owner (`services/menu_items.rs`); giá làm tròn nửa lên tới bội `PRICE_STEP = 1000` (hằng), giá gốc > giá bán, tên 1–80 không trùng trong danh mục (không phân biệt hoa thường, bỏ qua món đã xóa), mô tả ≤ 300; PUT sửa từng phần; audit `menu_item.create/update`; chưa có ảnh, danh sách/lọc/xóa (C-05). Chi tiết: [[mon-an-menu]].
- D-03 (migration `tables` + API CRUD bàn) xong (PR #58): `2026_12_05_000020_create_tables_table.rs`, `/branches/{branch}/tables` (Owner/Manager), token QR 24 ký tự ngẫu nhiên unique, tên ≤ 30 không trùng trong chi nhánh, ghế 1–100 mặc định 4, xóa cứng, PUT không đổi token (D-06); `count_tables` của D-01 nay đếm bàn thật (khu vực còn bàn → 409). Chi tiết: [[ban-va-qr]], [[api-khu-vuc]].
- Lưu ý CI: `clippy`/`rustfmt` mặc định không chạy được trong sandbox (toolchain 1.99 thiếu component); dùng `~/.rustup/toolchains/stable-*/bin/rustfmt --edition 2024 --config-path .` và đọc log CI để bắt lỗi clippy (đã gặp `items_after_test_module`, `needless_borrows_for_generic_args`).
- B-09 xong (PR #85): FE nút Tạm đóng/Mở lại (chỉ Owner) ở `BranchListView.vue`; `ScanView` hiện "Quán đang tạm nghỉ" khi `branch_unavailable`; `lib/branches.ts` thêm `pauseBranch`/`reopenBranch`.
- H-06 xong (PR #87): `GET /api/customer/sessions/{token}/orders` (chỉ đọc, `handlers/orders.rs`) trả `session.status`, `batches[].items[]` (snapshot) và `total` không tính món `cancelled`; token sai → 404 `invalid_session_token`; phiên `closed` vẫn đọc được; chưa phân trang/realtime.
- E-03 xong (PR #86): `GET/PUT/DELETE /branches/{branch}/item-prices[/{item}]` (`handlers/branch_item_prices.rs`), migration thêm `branch_item_overrides.price` (nullable); DELETE = "Trở về giá chung"; giá làm tròn bằng `round_price`; audit `branch_item.price`. Test cục bộ trên MySQL và CI đều qua.
- **E-13** xong (PR #117): sửa race condition trong `branch_item_prices::update` (2 request cùng sửa giá → lỗi 500) — đổi sang 1 câu `INSERT ... ON DUPLICATE KEY UPDATE`; test `tokio::join!` 2 request đồng thời. Phát hiện bug `db::table().upsert()` của laravel-rust 0.1.6 dưới tải đồng thời — xem [[kien-truc-cong-nghe]]. Pattern cũ (SELECT COUNT + rẽ nhánh) còn ở `branch_item_overrides.rs`, `branch_item_sold_out.rs`, chưa sửa. Chi tiết nghiệp vụ: [[menu-va-da-chi-nhanh]].
- **C-15** xong (PR #116): `POST /menu/items/{id}/duplicate` nhân bản món menu chung (Owner) + nút FE ở `/admin/menu/items`. Phát hiện phụ: CORS thiếu `menu/*` trong `cors.rs` — chưa sửa, xem [[mon-an-menu]].
- **F-04** xong (PR #115, FE): `app/fe/src/lib/customerMenu.ts` — type `MenuItem`/`MenuCategory`/`CustomerMenu` + dữ liệu giả `fakeCustomerMenu`, chuẩn bị cho F-05…F-12. Xem [[kien-truc-cong-nghe]].
- **F-05** xong (PR #123, FE): `components/customer/MenuHeader.vue` + type `MenuHeader`/`fakeMenuHeader` trong `lib/customerMenu.ts` — đầu trang menu khách (logo, chi nhánh, bàn, giờ mở cửa, thông báo). Logo/giờ/thông báo là dữ liệu giả vì hợp đồng E-11 chưa có trường này; chi nhánh và bàn lấy từ phiên quét (F-03).
- **D-07** xong (PR #125, FE): màn bàn có Tải PNG/SVG và Đổi QR (gọi API D-06). `lib/qr.ts` sinh QR ở trình duyệt bằng thư viện `qrcode`; URL `window.location.origin/m/<mã-chi-nhánh>/<token>`. PDF hàng loạt là D-08, QR chung là D-09.
- **E-04** xong (PR #124, FE): `/admin/menu/branch` hiện giá hiệu lực, nhãn "Giá riêng (giá chung X)", đặt giá riêng và "Trở về giá chung" (API E-03); `lib/branchMenu.ts`. Không cập nhật lạc quan, giá lấy từ phản hồi BE.
- **F-06** xong (PR #128, FE): `components/customer/CategoryBar.vue` — thanh danh mục dính, cuộn ngang, bấm cuộn tới danh mục, IntersectionObserver cập nhật mục đang xem; danh mục rỗng bị ẩn; dữ liệu giả F-04.
- **F-10** xong (PR #127, FE): `lib/cartLine.ts` — `lineUnitPrice`, `lineTotal`, `lineKey` (khóa gộp dòng = JSON `[itemId, variantId, topping sắp xếp, note.trim()]`); F-11 dùng lại, đổi định dạng khóa phải migrate giỏ đã lưu.
- **E-14** xong (PR #129, BE): `branch_item_prices::destroy` thêm `AND price IS NOT NULL`, chỉ ghi audit khi rows_affected ≥ 1; test 2 request đồng thời chỉ sinh 1 audit.
- **F-07** xong (PR #132, FE): `MenuItemCard.vue`, `MenuItemList.vue` (`components/customer/`) — tên, mô tả, giá, nhãn, "Tạm hết" mờ, ảnh lazy-load; `MenuItem` thêm trường tùy chọn `description`, `image_url`, `labels` (hợp đồng E-11 chưa có, BE cần bổ sung khi nối API thật).
- **F-11** xong (PR #131, FE): `stores/cart.ts` — thêm, gộp dòng theo `lineKey`, sửa, xóa, lưu `localStorage` khóa `sora-cart` (BR-12); tối đa 99/dòng, giỏ không lưu giá.
- **R-01** xong (PR #133, BE): `GET /branches/{branch}/reports/revenue?from&to` (`handlers/reports.rs`, route ở `web.rs`) — doanh thu = món `served` của phiên `closed`, ngày theo UTC+7, mặc định 7 ngày, tối đa 92 ngày; Manager chỉ chi nhánh mình. R-02 (FE) dùng hợp đồng này.
- **F-08** xong (PR #135, FE): `lib/searchText.ts` (`foldVietnamese`, `matchesQuery`) + ô tìm trên `CustomerHomeView.vue` — truy vấn tách từ, mọi từ phải có trong tên món (bỏ dấu, đ→d); danh mục hết món khớp thì ẩn.
- **F-12** xong (PR #136, FE): màn giỏ hàng `/m/cart` (`views/customer/CartView.vue`) — sửa SL, xóa dòng, ghi chú ≤ 200 (`setNote` trong store giỏ, đổi khóa dòng, gộp nếu trùng), tổng tiền; tên/giá tạm từ `fakeCustomerMenu`; nút "Gửi đơn" chờ H-04.
- **H-02** xong (PR #137, BE): `services/cart.rs::price_cart` — kiểm tra và định giá giỏ, lỗi theo dòng (không còn bán, hết món, đổi giá, ngoài khung giờ, tùy chọn sai, SL sai; BR-01/02/08), SL 1..=99; chưa xét khung giờ danh mục; chưa có endpoint (H-03).
- **F-09** xong (PR #139, FE): `ItemDetailSheet` + `lib/itemDetail.ts` — chọn biến thể (1, bắt buộc), topping theo min/max, ghi chú ≤ 200, SL 1–99, tổng tiền, thêm vào giỏ qua store. `MenuItem` có thêm `variants`/`toppings`/`topping_min`/`topping_max` (tùy chọn; BE E-11 cần trả khi nối API).
- **E-06** xong (PR #140, FE): màn `/admin/sold-out` (`views/admin/SoldOutView.vue`, `lib/soldOut.ts`) — công tắc Đang bán / Tạm hết theo chi nhánh đang làm việc, gọi API E-05, có ô tìm bỏ dấu; mở cho mọi vai trò có chi nhánh. Chưa có đường dẫn từ KDS cho kitchen.
- **R-02** xong (PR #141, FE): màn `/admin/reports` (`views/admin/RevenueView.vue`, `lib/revenue.ts`) — chọn khoảng ngày (mặc định 7 ngày giờ VN, tối đa 92 ngày), thẻ tổng và bảng từng ngày, dùng API R-01; route `managementOnly`.
- **RT-02** xong (PR #143, BE): kênh private `user.{id}` (`routes/channels.rs`, `user_channel`) — chỉ đúng tài khoản có id = `{id}` nghe được, Owner cũng không nghe kênh người khác, chưa đăng nhập bị từ chối; 3 test trong `channels_realtime.rs`. P-08 dùng kênh này.
- **R-04** xong (PR #145, BE): `GET /branches/{branch}/reports/top-items` (`handlers/reports.rs`, tách `date_range` dùng chung với R-01) — top bán chạy/bán ế theo SL hoặc doanh thu, lọc danh mục + khung giờ VN, `limit` mặc định 10 tối đa 50; chỉ tính món served của phiên closed. R-05 (FE) dùng hợp đồng này.
- **E-12** xong (PR #149, BE+FE): cột `branch_item_overrides.reopen_next_day`; `PUT /branches/{b}/sold-out/{item}` nhận `reopen_next_day`; job `reopen_sold_out` (`src/console/mod.rs`) chạy 17:00 UTC = 00:00 giờ VN, cần `schedule:run` mỗi phút ở môi trường triển khai; checkbox ở `SoldOutView.vue`.
- **R-03** xong (PR #148, BE+FE): `revenue` nhận `group=day|week|month` (tuần bắt đầu thứ Hai giờ VN, `date` = đầu kỳ, kỳ biên chỉ tính phần trong from..to, sai -> 422); ô "Xem theo" ở `RevenueView.vue`.
- **Q-04** xong (PR #147, FE): `MenuItemFormDialog.vue` có bước xác nhận BR-13 — liệt kê chi nhánh giữ giá riêng, mặc định giữ, tích ô để đè (gọi `PUT base-price` của Q-03).
- **H-03** xong (PR #152, BE): `POST /api/customer/sessions/{token}/orders` (`handlers/orders.rs`) — idempotency theo `idempotency_key` (BR-03, trùng trả 200 `replayed`, khóa phiên khác 409), 1..50 dòng × 1..99 phần (BR-17), tự xác nhận nếu `auto_confirm`, lỗi theo dòng `errors.line_N`, rate limit 10 lượt/5 phút/phiên. Chưa có test rate limit và thông báo bếp realtime.
- **R-05** xong (PR #151, FE): màn `/admin/reports/top-items` (`TopItemsView.vue`, `lib/topItems.ts`) dùng API R-04; lọc ngày, danh mục, khung giờ, bán chạy/ế, theo SL/doanh thu; mục nav "Top món".
- **Q-05** xong (PR #153, BE): `POST /menu/items/bulk-price` (Owner; `handlers/pricing.rs`) — mode percent|amount, scope all|category|items, `apply=false` là xem trước; làm tròn nửa lên theo hằng `PRICE_STEP` (chưa là cấu hình thật); giữ giá riêng chi nhánh; món giá âm/không nhỏ hơn giá gốc vào `skipped`.
- **Q-03** xong (PR #144, BE): `GET /menu/items/{id}/price-overrides` và `PUT /menu/items/{id}/base-price` (`handlers/pricing.rs`, chỉ Owner) — đổi giá chung, mặc định giữ giá riêng; `override_branches=true` đặt giá riêng về NULL và ghi `price_history`. Q-04 (FE) làm màn xác nhận.

## Batch 2026-12-06 (4): C-07, RT-03

- **C-07** xong (FE): hộp thoại thêm/sửa món `MenuItemFormDialog.vue` trên `/admin/menu/items`, kiểm tra client theo bảng 4.2 (`lib/menuItems.ts`); BE làm tròn giá và kiểm trùng tên, lỗi 422 hiện dưới ô. Chưa có ảnh (C-08), nhóm tùy chọn (C-12).
- **RT-03** xong (FE): `useEcho()` + `ConnectionBanner`, xem [[thoi-gian-thuc]].
- **E-10** xong (BE): `services/effective_menu.rs` `for_branch(branch_id)`, giá = COALESCE(override.price, price), loại món tắt/ẩn/xóa mềm/danh mục ẩn/món riêng chi nhánh khác; chưa có endpoint (E-11), chưa lọc khung giờ và trạng thái duyệt. Test chạy lại trên MariaDB, toàn bộ `cargo test` đạt.

## Batch 2026-12-07: P-01, Q-01, R-00

- **P-01** xong (BE): migration cột `menu_items.approval_status` (default `approved`) + bảng `item_approvals` (`item_id`, `proposed` JSON/text, `submitted_by`, `submitted_at`, `decision`, `decided_by`, `decided_at`, `reject_reason`); chỉ migration + 1 test tích hợp, chưa API/UI. Chi tiết: [[mon-rieng-va-duyet]], [[mo-hinh-du-lieu]].
- **Q-01** xong (BE): bảng `price_history` (`item_id`, `branch_id` null=giá chung, `old_price`, `new_price`, `changed_by`, `changed_at`) + hàm dùng chung `record_price_change` trong `services/menu_items.rs`, gọi từ `menu_items::update` (C-04) và `branch_item_prices::update`/`destroy` (E-03, gồm "trở về giá chung"); không ghi khi món vừa tạo hoặc giá không đổi. Chưa có API đọc (Q-02). Chi tiết: [[mo-hinh-du-lieu]].
- **R-00** xong (BE): seeder `orders()` (`database/seeders/orders.rs`) sinh `table_sessions` đã đóng kèm `order_batches`/`order_items` trên 10 ngày × 2 chi nhánh, có món `served` và `cancelled`, 1 ngày trống và 1 phiên doanh thu = 0 làm trường hợp biên; idempotent qua `idempotency_key` tiền tố `seed-r00-`, nối vào seeder tổng `database()`. Chi tiết: [[bao-cao]].
- Cả 3 hạng mục tự cài MySQL/MariaDB cục bộ trong sandbox CI để chạy `cargo test` (chưa có sẵn DB test).
- **H-04** xong (PR #157, FE): màn `/m/confirm` (`ConfirmView.vue`, `lib/orders.ts`) gọi `POST .../orders` (H-03); khóa nút khi đang gửi, `idempotency_key` giữ nguyên khi thử lại cùng giỏ (BR-03), thành công thì xóa giỏ về `/m`. Chưa có lỗi theo dòng (H-05), hỏi lại BR-17, màn theo dõi đơn.
- **H-05** xong (PR #166, FE): `ConfirmView.vue` đọc lỗi 422 theo dòng (`parseLineIssues` trong `lib/orders.ts`): hết món/ngoài giờ có nút Bỏ món, đổi giá có nút Đồng ý giá mới rồi gửi lại (kèm `seen_price`).
- **C-12** xong (PR #170, FE): phần "Nhóm tùy chọn" trong form sửa món (`ItemOptionGroupsSection.vue`), gắn/bỏ/đổi thứ tự có hiệu lực ngay qua API C-11; món mới phải lưu trước.
- **S-09** xong (PR #169, FE): màn `/admin/table-sessions` đóng bàn (xác nhận) / mở lại (Manager/Owner, 10 phút). BE S-07/S-08 chưa có: FE bám hợp đồng giả định ghi đầu `lib/tableSessions.ts`.
- **E-07** xong (PR #168, BE): bảng `branch_option_overrides` + API `GET|PUT /branches/{branch}/option-sold-out`; CI (fmt, clippy, test MySQL) xanh. Chưa áp vào menu khách/giá đơn (hạng mục sau).
- **S-01** xong (PR #173, BE): `GET /branches/{branch}/order-batches/pending` và `POST .../{id}/confirm` (ghi `confirmed_by/at`, món pending → cooking); CI xanh.
- **G-02** xong (PR #174, FE): nút "Gọi nhân viên" + `CallStaffSheet.vue`, gọi API G-01.
- **E-08** xong (PR #172, FE+BE): khu "Tùy chọn" ở `/admin/sold-out`; thêm `GET /branches/{branch}/option-groups` (mọi vai trò vận hành) vì `/menu/option-groups` chỉ Owner; CI xanh.
- **F-13** xong (PR #176, FE): thẻ món khóa khi chi nhánh đóng cửa (BR-07) hoặc ngoài khung giờ món, nhãn "Bán từ 6:00" (BR-08). Menu vẫn dữ liệu giả; thêm `available_now`/`sale_from` vào `MenuItem` làm hợp đồng đề xuất cho E-11; chưa kiểm tra lại ở server khi gửi đơn.
- **S-02** xong (PR #177, FE): màn `/admin/orders` liệt kê lượt chờ xác nhận, nút Xác nhận gọi API S-01; chưa realtime (RT-*).
- **S-07** xong (PR #178, BE): `GET /branches/{b}/sessions`, `POST .../{id}/close` (409 `session_has_pending_items`/`session_closed`, ghi `closed_by/at`, `items_total`, nhật ký). Có thêm `?force=true` (đóng dù còn món chưa xong, các món đó chuyển `cancelled`) — ngoài lộ trình, FE chưa dùng.
- **S-08** xong (PR #180, BE): `POST /branches/{b}/sessions/{id}/reopen` (Manager/Owner, trong 10 phút; 409 `reopen_window_expired`/`session_not_closed`/`table_has_open_session`; ghi nhật ký). Món bị hủy do đóng `force` không được khôi phục.
- **H-07** xong (PR #181, FE): trang `/m/orders` (`OrdersView.vue`) hiện từng lượt và trạng thái từng món, món hủy gạch ngang; bám API H-06 thật. Chưa có nút điều hướng tới trang, chưa realtime (RT-06).
- **S-11** xong (PR #182, FE): màn `/admin/ready` "Chờ bưng", nút "Đã bưng". BE S-10 chưa có: FE bám hợp đồng giả định ở đầu `lib/readyItems.ts`.
- **S-12** xong (PR #184, BE): `GET /branches/{branch}/table-map` (Owner/Manager/Staff) → khu vực kèm bàn `{id, name, seats, status empty|occupied|pending_confirm|calling, session_id, opened_at, seated_minutes, items_count}`; ưu tiên calling > pending_confirm > occupied.
- **S-13** xong (PR #186, FE): màn `/admin/table-map` "Sơ đồ bàn" tô 4 màu theo khu vực, đã khớp hợp đồng thật S-12; chưa realtime.
- **H-09** xong (PR #185, FE): `OrdersView.vue` hiện "Cảm ơn quý khách" khi phiên đã đóng (`status = closed` hoặc 409 `session_closed`), gợi ý quét lại QR (BR-06).
- **S-16** xong (PR #189, BE): `POST /branches/{branch}/sessions/{id}/move` body `{table_id}` (Owner/Manager/Staff); 409 `session_closed`/`table_has_open_session`, 422 `errors.table_id` (bàn tắt/khác chi nhánh); khóa `FOR UPDATE`, nhật ký `session.move`. Realtime báo khách (RT-07) chưa làm.
- **S-17** xong (PR #190, FE): nút "Chuyển bàn" trên `/admin/table-map`, chọn bàn đích `status === empty`, route/body khớp S-16; chưa chạy với BE thật.
- **D-08** xong (PR #188, FE): nút "In standee A6" ở `TableListView.vue` (`lib/standee.ts`, CSS `@page`, `window.print()`), chỉ in bàn đang bật; chưa xem thử bản in thật, chưa kiểm tra quyền `/brand` với Manager.
- **C-14** xong (PR #192, FE): tay cầm kéo thả ở `/admin/menu/categories` và `/admin/menu/items` (`lib/dragSort.ts`, Pointer Events + phím mũi tên), gọi API reorder C-13, lỗi thì hoàn tác; món chỉ kéo khi lọc đúng một danh mục; chưa thử trên cảm ứng thật, chưa tự cuộn sát mép.
- **S-18** xong (PR #194, BE): `POST /branches/{branch}/sessions/{id}/merge` body `{source_session_id}` (id = phiên đích; Owner/Manager/Staff); 422 `source_session_id`, 409 `session_closed`; bảng `session_tables` giữ bàn phụ, món/lượt/yêu cầu gọi chuyển sang phiên đích, phiên nguồn đóng với `items_total = 0`; QR và sơ đồ bàn nhận bàn phụ; nhật ký `session.merge`; chưa chặn mở lại (S-08) phiên nguồn đã gộp; chưa có UI.
- **RT-12** xong (PR #193, FE): composable `useResyncOnReconnect(reload)` gọi hàm tải lại khi Echo về `connected` sau `offline`; chưa gắn vào màn nào (RT-04..RT-08).
- **S-19** xong (PR #196, FE): nút "Gộp bàn" trên `/admin/table-map` (`mergeSession`, `mergeSources` trong `lib/tableMove.ts`); bàn bấm là bàn đích, chọn bàn nguồn; lỗi 409/422 hiện trong hộp; khớp S-18; chưa chạy với BE thật.
- **S-20** xong (PR #197, BE): job `stale_sessions` chạy mỗi giờ (`console/mod.rs`); phiên mở > 6 giờ không lượt gọi: chưa có món → tự đóng (audit `session.auto_close`, không đặt `closed_by`), có món → chỉ ghi audit `session.stale_warning` (tối đa 1 lần/6 giờ); chưa có kênh thông báo thật cho nhân viên.
- **K-01** xong (PR #198, BE): `GET /branches/{branch}/kitchen/items[?station=kitchen|bar|counter]` (vai trò Kitchen; Owner/Manager bắt buộc `?station`); trả danh sách phẳng món `cooking` của phiên `open`, cũ nhất lên đầu; 422 `station`; Kitchen lấy trạm từ `user_branches.station`; chưa có FE (K-02).
- **K-02** xong (PR #200, FE): màn `/kds` (`views/kds/KdsBoardView.vue`, `lib/kdsCards.ts`) gom món theo `batch_id` thành thẻ (bàn, giờ gọi, phút chờ, ghi chú tô nổi); thăm dò 30 giây (realtime để RT-05); Owner/Manager chọn trạm; chưa chạy với BE K-01 thật.
- **S-03** xong (PR #202, BE): `PATCH /branches/{branch}/order-batches/{id}` body `{note?, items?:[{id, qty?, note?}]}` (Owner/Manager/Staff); chỉ giảm số lượng, 0 là bỏ món, không cho bỏ hết món (dùng S-05); 409 `batch_not_pending`/`session_closed`, 422 `items`/`note`; chưa có FE.
- **S-14** xong (PR #201, BE+FE): `POST /branches/{branch}/tables/{table}/open-session` (không body; Owner/Manager/Staff), 201 trả phiên mới; 409 `table_inactive`/`table_has_open_session`; audit `session.open`; nút "Mở bàn" trên bàn trống ở `/admin/table-map` (`openSession` trong `lib/tableMove.ts`).
- **S-04** xong (PR #205, FE): nút "Sửa" trên `/admin/orders` bớt số lượng (0 là bỏ món), sửa ghi chú món/lượt qua `PATCH` của S-03 (`updateBatch` trong `lib/serviceBatches.ts`); chặn ở client: ngoài khoảng 0..số gốc, bỏ hết món, ghi chú lượt > 500; 409 tải lại danh sách; chưa chạy với BE thật.
- **K-03** xong (PR #206, BE): `POST /branches/{branch}/kitchen/items/{id}/ready`, `POST .../kitchen/batches/{id}/ready`, `POST .../kitchen/items/undo` body `{ids}` (1-100); vai trò Owner/Manager/Kitchen, trạm như K-01 (422 `station`); 409 `item_not_cooking`/`item_not_ready`/`no_cooking_items`/`session_closed`; khóa `FOR UPDATE`, một món lỗi thì rollback cả lô; ghi/xóa `ready_at`; hoàn tác không giới hạn thời gian ở BE (10 giây là việc của FE K-04); không audit; chưa có FE.
- **K-06** xong (PR #204, FE): hộp "Gộp món" trên màn KDS, `mergeItems` trong `lib/kdsCards.ts` gộp theo tên + tùy chọn + ghi chú, cộng số lượng, liệt kê bàn ("Phở bò × 7 — B1, B2"); gộp trên toàn bộ món mọi lượt gọi.
- **B-10** xong (PR #209, FE/QA): 15 ảnh `/admin/brand` ở 390/820/1280 px + `T-B10-testcase.md` ở `.specify/specs/B-02/evidence/`, 9/10 kịch bản PASS; lỗi L1–L4 ở `.specify/specs/B-10/evidence/loi-phat-hien.md`; không sửa code ứng dụng. Chi tiết: [[api-thuong-hieu]], [[dang-nhap-va-phien]].
- **C-08** xong (PR #210, BE+FE): cột `menu_items.image_url` VARCHAR(500) (migration `2026_12_19_000001`), `clean_image` kiểm URL `http(s)://` ≤ 500 (rỗng = xóa, bỏ trường khi PUT = giữ nguyên, sai → 422 `image_url`), trả trong API món + menu hiệu lực/khách, nhân bản chép ảnh; FE `ImageUploader purpose="item"` trong `MenuItemFormDialog.vue`; chưa có thumbnail ở danh sách món. Chi tiết: [[mon-an-menu]].
- **B-11** xong (PR #164 + #208 + #213, BE+QA): URL ký/hiển thị ảnh dùng địa chỉ công khai (`AWS_PUBLIC_ENDPOINT`/`AWS_URL`, đĩa `s3_public`), CORS bucket; đã xác minh T007 thật bằng Docker Kiri + trình duyệt headless (logo tải lên Garage và hiển thị lại được). Chi tiết: [[luu-tru-file]].
- **C-16** xong (PR #215, BE+FE): `POST /menu/items` nhận `branch_ids` tùy chọn (vắng = tất cả; mảng = chỉ các chi nhánh đó bán, chi nhánh khác `branch_item_overrides.enabled = false`; rỗng/sai → 422 `branch_ids`); FE mục "Áp dụng cho chi nhánh" trong form thêm món. Chi tiết: [[menu-va-da-chi-nhanh]].
- **D-09** xong (PR #214, BE+FE): `GET /api/customer/branches/{code}/menu` (404 `invalid_branch_code`, 409 `branch_unavailable`), trang khách `/m/b/:branchCode` chỉ xem menu (`BranchMenuView.vue`), nút tải QR chi nhánh PNG/SVG ở `/admin/tables`. Chi tiết: [[quet-qr-mo-phien]], [[ban-va-qr]].
- **E-09** xong (PR #219, BE+FE): khung giờ bán riêng chi nhánh — cột `time_from`/`time_to` trên `branch_item_overrides` (migration `2026_12_19_000002`), `GET/PUT/DELETE /branches/{branch}/item-hours[/{item}]`, `effective_menu` dùng `COALESCE` theo khung giờ riêng (BR-08), FE màn Menu tại chi nhánh. Chi tiết: [[menu-va-da-chi-nhanh]].
- **H-08** xong (PR #218, BE+FE): `POST /api/customer/sessions/{token}/items/{id}/cancel` (chỉ phiên `open`, lượt gọi + món `pending`), nút Hủy món Chờ xác nhận ở `/m/orders`. Chi tiết: [[xu-ly-don-va-kds]], [[luong-khach-goi-mon]].
- **S-05** xong (PR #217, BE): `POST /branches/{branch}/order-items/{id}/cancel` (SERVICE + `require_branch`; món `pending` không cần lý do; món `cooking` chỉ Owner/Manager + bắt buộc lý do ≤ 500; 409 `item_not_cancellable`/`session_closed`; audit `order_item.cancel`). Chi tiết: [[xu-ly-don-va-kds]], [[quy-tac-nghiep-vu]].
- **S-06** xong (PR #223, FE): hộp thoại `CancelItemDialog.vue` (gợi ý BR-09 + lý do tự do ≤ 500), nút "Hủy món" ở `/admin/orders` (món chờ) và `/kds` (món đang làm, chỉ Owner/Manager); dùng API S-05. Chi tiết: [[xu-ly-don-va-kds]].
- **S-10** xong (PR #221, BE): `GET /branches/{branch}/order-items/ready` và `POST /branches/{branch}/order-items/{id}/serve` (409 `item_not_ready`/`session_closed`, khóa `FOR UPDATE`, ghi `served_at`, không audit). Khớp FE S-11. Chi tiết: [[xu-ly-don-va-kds]].
- **S-15** xong (PR #222, BE+FE): `POST /branches/{branch}/sessions/{id}/orders` (lượt gọi `source = 'staff'`, dùng chung helper H-03, không chặn `ordering_enabled`), màn `/admin/sessions/:id/order` (`SessionOrderView.vue`, nút "Thêm món" ở sơ đồ bàn) dùng lại menu + giỏ khách. Chi tiết: [[xu-ly-don-va-kds]].
- **K-04** xong (PR #225, FE): màn KDS bấm "Sẵn sàng" từng món/cả thẻ (gọi K-03) + thanh Hoàn tác đếm ngược 10 giây; 409/404 hiện lỗi và tải lại bảng; chế độ Gộp món không có nút chuyển trạng thái. Chi tiết: [[xu-ly-don-va-kds]].
- **K-05** xong (PR #226, BE+FE): `GET /branches/{branch}/kitchen/settings` trả `kitchen_alert_minutes` cho nhóm quyền KITCHEN; thẻ KDS quá ngưỡng gắn class `sora-kds-card--alert` (`isOverdue` = `waitMinutes >= ngưỡng`, lỗi đọc dùng mặc định 15, không áp dụng chế độ gộp món). Chi tiết: [[xu-ly-don-va-kds]], [[api-chi-nhanh]].
- **G-03** xong (PR #227, BE+FE): API staff `GET /branches/{branch}/service-requests`, `POST .../{id}/acknowledge`, `POST .../{id}/resolve` (ghi `handled_by`/`handled_at`, khóa dòng chống race); màn `/admin/service-requests` + bàn `calling` nhấp nháy trên sơ đồ bàn (thăm dò 10 giây, chưa realtime). Chi tiết: [[goi-nhan-vien]], [[ban-va-qr]].
- **RT-04** xong (PR #229, BE+FE): `OrderBatchCreated` (`order.batch.created`, private `branch.{id}.service`, `immediately`) phát khi tạo lượt `pending`; `PendingBatchesView.vue` nghe kênh chi nhánh rồi tải lại danh sách (không replay/auto_confirm). Chi tiết: [[thoi-gian-thuc]].
- **RT-05** xong (PR #231, BE+FE): `OrderBatchConfirmed`/`OrderItemCancelled` (private `branch.{id}.kitchen`, `immediately`) phát khi xác nhận lượt, auto_confirm, hủy món; KDS `subscribeKitchen` tải lại khi có event, giữ thăm dò 30 giây. Chi tiết: [[thoi-gian-thuc]].
- **RT-06** xong (PR #230, BE+FE): `OrderItemStatusChanged` (public `session.{token}`, `immediately`, không chứa token trong payload) phát sau commit ở mọi lần đổi trạng thái món; `OrdersView.vue` cập nhật tại chỗ bằng `applyItemStatus` (idempotent). Chi tiết: [[thoi-gian-thuc]], [[luong-khach-goi-mon]].
- **Q-07** xong (BE): `GET /menu-items/{id}/price-history` (`handlers/pricing.rs::history`, nhóm `MANAGEMENT` — Owner + Manager, không giới hạn theo chi nhánh được giao vì là dữ liệu toàn hệ thống của món), đọc `price_history` (Q-01) LEFT JOIN `branches` (branch_id NULL = giá chung), mới nhất trước; trả `{"items": [...]}` khớp đúng hợp đồng FE đã chốt ở Q-02. **Q-02 nay đã ✅** (FE từ PR #165 + endpoint này).
- **Q-02** (PR #165) FE xong từ trước, nay chạy được thật nhờ Q-07.
- **R-08** xong (PR #158, BE): `GET /branches/{branch}/reports/revenue/export` ghi CSV vào đĩa `private` (`AWS_PRIVATE_BUCKET`) và trả URL tạm 5 phút. Chưa chạy thật với Garage; file không tự xóa (cần lifecycle bucket). Chưa có FE, chưa xuất top món.
- **Q-06** xong (PR #156, FE): màn `/admin/menu/bulk-price` (Owner, `BulkPriceView.vue`, `lib/bulkPrice.ts`) dùng API Q-05: xem trước rồi áp dụng; sửa ô thì xóa bản xem trước; hiện chi nhánh giữ giá riêng (BR-13) và món bị bỏ qua.

## Batch 2026-12-19: RT-07, R-06, P-02

- **RT-07** (PR #235, BE+FE): `TableSessionClosed` (đóng bàn, tự đóng BR-11) và `TableSessionMoved` phát sau commit trên `session.{token}`; `SessionChannel.vue` ở `CustomerLayout` cho mọi trang khách. Trang con dùng chung kênh chỉ `stopListening`, không `leaveChannel`. `GET /customer/sessions/{token}/orders` thêm `session.table_id|table_name|merged_table_ids`. Chưa có sự kiện gộp bàn/mở lại phiên; khách ở bàn đã gộp không đổi theo bàn chính.
- **R-06** (PR #233, BE+FE): `GET /branches/{branch}/reports/cancellations?from&to&page` (Owner/Manager), màn `/admin/reports/cancellations` (ai, chi nhánh, lúc nào, lý do, giá trị; 50 dòng/trang). Đóng bàn cưỡng bức ghi người hủy, `cancelled_at`, lý do "Đóng bàn". Toàn chuỗi để R-09; chưa lọc theo người/lý do, chưa xuất CSV.
- **P-02** (PR #234, BE): `GET|POST /branches/{branch}/own-items`, `PUT .../{id}`, `POST .../{id}/submit` (Owner/Manager chi nhánh được giao); chỉ sửa/gửi món Nháp hoặc Từ chối (409). Menu hiệu lực (menu khách, giỏ, gửi đơn) và top món chỉ lấy món riêng `approved`. P-04 cần ghi vào bản `item_approvals` mới nhất và xóa cache menu.

## Batch 2026-12-20: R-07, P-04

- **R-07** (PR #237, BE+FE): `GET /branches/{branch}/reports/service-times?from&to` (Owner/Manager), màn `/admin/reports/service-times`. Tính theo dòng món `served` (mọi phiên, không nhân số lượng), lọc ngày phục vụ giờ VN (mặc định 7 ngày, tối đa 92); dòng thiếu mốc không tính vào chặng đó; đơn tự xác nhận có chặng xác nhận = 0. Chưa chia theo ngày/trạm, chưa xuất CSV.
- **P-04** (PR #238, BE): `POST /branches/{branch}/own-items/{id}/approve|reject` (chỉ Owner, chỉ món Chờ duyệt, sai trạng thái 409 `item_not_pending`); lý do từ chối bắt buộc ≤ 500 ký tự; duyệt kiểm lại luật món; ghi bản `item_approvals` mới nhất, audit, xóa cache menu. Chưa có API hàng chờ toàn chuỗi (P-05); `approve` chưa áp `proposed` cho bản sửa món đã duyệt (P-07).
- Lỗi có sẵn chưa sửa: `POST /auth/login` không trả `branches`, người không phải Owner phải tải lại trang mới thấy chi nhánh.
- **RT-08** (PR #239 + #242, BE+FE): `MenuChanged` trên `branch.{id}.menu`; menu chi nhánh, menu tại bàn, giỏ, xác nhận cập nhật ngay (BR-01). Menu trả `option_groups`; server chặn tùy chọn hết tại chi nhánh. Đầu trang menu (giờ mở cửa, thông báo) còn dữ liệu giả.
- **RT-09** xong (PR #244, FE): `composables/useAlertSound.ts` (beep WebAudio, không file âm thanh, mặc định tắt) + `components/AlertSoundToggle.vue`, gắn ở `/admin/orders` và `/kds`; kêu khi lần tải lại im lặng thấy id lượt gọi/thẻ mới (không kêu lần tải đầu hay đổi chi nhánh/trạm); không lưu trạng thái bật qua tải lại; chưa nghe thử trên trình duyệt thật.
- **P-05** xong (PR #243, FE): `/admin/menu/pending-approvals` (ownerOnly, mục "Món chờ duyệt"): liệt kê món riêng `pending` của chi nhánh đang chọn (`GET /branches/{id}/own-items`), nút Duyệt và Từ chối (lý do bắt buộc, gửi đã trim); 409 `item_not_pending` báo lỗi rồi tải lại; chưa gộp theo toàn chuỗi vì BE chưa có API đó.
- **R-09** xong (PR #245, BE+FE): `GET /reports/revenue/chain?from&to` (chỉ Owner; mặc định 7 ngày, tối đa 92; 422 sai ngày) trả `{from, to, branches:[{branch_id, code, name, sessions, items, revenue, avg_per_session}], totals}` bằng cách tái dùng `revenue_data` của R-01 theo từng chi nhánh (gồm chi nhánh ngừng hoạt động); màn `/admin/reports/chain` (mục "Toàn chuỗi"); chỉ theo ngày.

## Batch 2026-12-22

- **RT-11** (PR #249, BE+FE): `useServiceChannel.ts`; màn Yêu cầu, Chờ bưng, Sơ đồ bàn tự tải lại.
- **P-03** (PR #248, FE), **P-06** (PR #247, test) — xem [[mon-rieng-va-duyet]].
- Lỗi phát hiện, chưa sửa: chi nhánh bật `auto_confirm` tạo món `pending` trong khi KDS chỉ lấy `cooking`, nên đơn tự xác nhận không hiện ở bếp (`handlers/orders.rs`).

## Batch 2026-12-24

- **RT-10** (PR #253, FE): tô đỏ + nhắc âm thanh khi yêu cầu khách quá 3 phút ở `pending`, màn `/admin/service-requests`. Xem [[goi-nhan-vien]].
- **R-10** (PR #252, FE): đánh dấu chi nhánh cao/thấp nhất theo cột, dòng trung bình, sắp xếp theo cột trên `/admin/reports/chain` (R-09); không đổi API.
- **P-08** (PR #254, BE+FE) — xem [[mon-rieng-va-duyet]].

## 2026-12-25 — P-07

- **P-07** (PR #256, BE) — xem [[mon-rieng-va-duyet]].

## Batch 2026-12-25 — T-01, T-02, T-04

- **T-01** (PR #264, BE): test hết hạn session bằng `app.travel(...)`. Xem [[kiem-thu-be]].
- **T-02** (PR #263, BE): sửa N+1 thật ở `chain_revenue` (R-09) + test hồi quy đếm query. Xem [[kiem-thu-be]], [[bao-cao]].
- **T-04** (PR #265, BE): test concurrency hủy món bằng `tokio::join!`. Xem [[kiem-thu-be]].
