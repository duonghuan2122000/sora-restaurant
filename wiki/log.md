# Log

## [2026-12-05] bootstrap | Tạo wiki mới cho dự án Sora Restaurant

Bootstrap wiki tại `wiki/` trong project root. Ingest toàn bộ nguồn hiện có:
- `docs/nghiep-vu.md` — nghiệp vụ đầy đủ
- `docs/lo-trinh.md` — lộ trình triển khai theo đợt/làn
- `docs/yeu-cau-phi-chuc-nang.md` — công nghệ & yêu cầu phi chức năng
- `prototype/index.html`, `prototype/README.md` — prototype UI/UX
- `app/be/**`, `app/fe/**` — trạng thái code thực tế (scaffold, chưa có nghiệp vụ)

Tạo 16 page: `tong-quan-du-an`, `vai-tro-va-quyen`, `luong-khach-goi-mon`, `menu-va-da-chi-nhanh`, `mon-rieng-va-duyet`, `ban-va-qr`, `xu-ly-don-va-kds`, `quy-tac-nghiep-vu`, `mo-hinh-du-lieu`, `bao-cao`, `kien-truc-cong-nghe`, `thoi-gian-thuc`, `luu-tru-file`, `prototype-ui`, `lo-trinh-trien-khai`, `trang-thai-code`. Đã cross-reference giữa các page nghiệp vụ, kiến trúc, lộ trình và trạng thái code.

Nhận định chính: dự án mới ở giai đoạn thiết kế xong, **code backend/frontend chỉ là scaffold trần**, chưa có migration/endpoint/màn hình nghiệp vụ nào — chưa bắt đầu Đợt 0 trong lộ trình. `trang-thai-code.md` sẽ cần cập nhật thường xuyên nhất khi code tiến triển.

## [2026-12-07] ingest | Batch R-00, Q-01, P-01 (3 hạng mục chạy song song qua sora-new-features)

Gộp wiki-note của 3 hạng mục thi công song song trong worktree riêng:
- **R-00**: seeder `orders()` sinh dữ liệu mẫu nhiều ngày/nhiều chi nhánh cho báo cáo.
- **Q-01**: migration `price_history` + ghi tự động khi đổi giá chung/giá chi nhánh.
- **P-01**: migration cột `menu_items.approval_status` + bảng `item_approvals` (nền cho làn P — món riêng & duyệt).

Cập nhật page: `bao-cao.md`, `mon-rieng-va-duyet.md`, `mo-hinh-du-lieu.md`, `lo-trinh-trien-khai.md`, `trang-thai-code.md`, `index.md`. Cả 3 hạng mục chỉ có migration/seeder BE, chưa có API/UI — P-02 (API Manager tạo/sửa món riêng) và Q-02 (xem lịch sử giá) đủ điều kiện làm tiếp.

## [2026-12-05] reorganize | Chuyển wiki từ cấu trúc phẳng sang cây thư mục theo domain

Theo yêu cầu người dùng: tổ chức lại 16 page từ phẳng ở wiki root sang 4 thư mục domain:
- `nghiep-vu/` — 10 page (tổng quan, vai trò, luồng khách, menu/đa chi nhánh, món riêng/duyệt, bàn/QR, đơn/KDS, quy tắc BR, mô hình dữ liệu, báo cáo)
- `cong-nghe/` — 3 page (kiến trúc, thời gian thực, lưu trữ file)
- `lo-trinh/` — 2 page (lộ trình triển khai, trạng thái code)
- `prototype/` — 1 page (prototype UI)

`index.md` và `log.md` giữ ở wiki root. Cập nhật `CLAUDE.md` (sơ đồ cây, quy ước thư mục) và `index.md` (ghi path thư mục cạnh từng mục). Link `[[Tên Page]]` giữ nguyên không path vì tên file vẫn duy nhất toàn wiki.

## [2026-12-05] ingest | N-02 Spike Garage (spec/plan/tasks/evidence + docs mục 1.3)
Cập nhật [[luu-tru-file]] (mục đã kiểm chứng, bỏ "điểm chưa chốt") và [[kien-truc-cong-nghe]]. Ba khả năng chạy được với Garage 2.6.0; ghi chú URL công khai qua web endpoint.

## [2026-12-05] ingest | Hạng mục N-01 — spike xác thực cho frontend tách riêng

Nguồn: `.specify/specs/N-01/` (spec, plan, research, tasks, evidence), `docs/yeu-cau-phi-chuc-nang.md` mục 1.5, code `app/be` (auth, web routes, User) và `app/fe` (api.ts, auth store). Kết luận: cookie session (nhóm `web`) + CSRF, cùng site; token là phương án dự phòng. Cập nhật: [[kien-truc-cong-nghe]], [[thoi-gian-thuc]], [[trang-thai-code]].

## [2026-12-06] ingest | N-07 Tách routes/api thành module theo làn

Ingest `.specify/specs/N-07/` (spec, plan, tasks, evidence). `api.rs` giờ chỉ giữ `/health` và gọi 14 module làn rỗng trong `src/routes/api/`; `route:list` không đổi. Cập nhật `lo-trinh/trang-thai-code.md`, `cong-nghe/kien-truc-cong-nghe.md`.

## [2026-12-05] ingest | N-06 MySQL cho test
Bật `.refresh_database()`, thêm `.env.testing.example`, `tests/database.rs`, hướng dẫn trong `app/be/CLAUDE.md`. Cập nhật `lo-trinh/trang-thai-code.md`. Spec: `.specify/specs/N-06/`.

## [2026-12-05] ingest | N-03 Spike Reverb tự host + queue worker
Nguồn: `.specify/specs/N-03/` (spec, plan, research, tasks, quickstart, evidence), code `app/be` (events.rs, routes/api/realtime.rs tạm, migration `jobs`, tests/broadcast_spike.rs), `docs/yeu-cau-phi-chuc-nang.md` mục 1.4 và 7. Kết luận: driver queue `database`; dev dùng `queue:work --sleep=1` (mặc định 3 s làm trễ ~3 s); qua queue ~0,29 s, immediately ~3 ms; sự kiện giữ khi worker tắt. Cập nhật: [[thoi-gian-thuc]], [[trang-thai-code]], [[kien-truc-cong-nghe]], [[lo-trinh-trien-khai]], index. Route thử `/api/realtime/spike/*` cần gỡ trước production.

## [2026-12-05] ingest | N-04 Spike Echo trên Vue nhận sự kiện
Nguồn: `.specify/specs/N-04/` (spec, plan, research, tasks, quickstart, evidence), code `app/fe` (`src/views/EchoSpikeView.vue`, `src/router/index.ts` thêm route `/spike/echo`, `app/fe/package.json` thêm `sass-embedded` để build SCSS), `docs/yeu-cau-phi-chuc-nang.md` mục 7. Kết luận: dùng `laravel-echo` + `pusher-js` qua `createEcho()` có sẵn; nhận event kênh public `spike.reverb` của N-03 trong dưới 2 giây; **phát hiện quan trọng** — phải gọi `.listen('.TênEvent', ...)` (dấu `.` ở đầu) vì Echo tự thêm tiền tố namespace kiểu Laravel PHP, còn backend laravel-rust phát tên trần. Bằng chứng kiểm chứng bằng script Node dùng chính `laravel-echo`/`pusher-js` (không có browser GUI trong môi trường agent). Cập nhật: [[thoi-gian-thuc]], [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | N-05 Spike POST /broadcasting/auth
Nguồn: `.specify/specs/N-05/` (spec, plan, research, tasks, quickstart, evidence), code `app/be` (channels.rs, events.rs, routes/api/realtime.rs, tests/broadcast_auth.rs), `app/fe` (lib/echo.ts, PrivateEchoSpikeView.vue). Cập nhật `cong-nghe/thoi-gian-thuc.md`, `lo-trinh/trang-thai-code.md`, `lo-trinh/lo-trinh-trien-khai.md`, `index.md`.

## [2026-12-05] ingest | N-12 Quy ước lỗi JSON ở BE
Nguồn: `.specify/specs/N-12/` (spec, plan, research, contracts, tasks, evidence), code `app/be/src/http/error.rs`, `tests/errors.rs`, `docs/yeu-cau-phi-chuc-nang.md` mục 8. Kết luận: chuẩn hóa qua `with_errors` + `errors.respond` (dựng lại body từ lỗi gốc, phủ cả lỗi do khung sinh); `ApiError::abort(status, code, message)` cho lỗi nghiệp vụ; header như `Retry-After` chưa được giữ. Môi trường: toolchain 1.99 không cài được, dùng `cargo +stable ... --ignore-rust-version`. Cập nhật: [[kien-truc-cong-nghe]], [[trang-thai-code]].

## [2026-12-05] ingest | N-14 Định dạng tiền VNĐ, giờ, ngày dùng chung (FE)
Nguồn: `.specify/specs/N-14/` (spec, plan, tasks, evidence), code `app/fe/src/lib/format.ts` + `__tests__/format.spec.ts`. Quy ước: tiền "45.000 đ" (ghép chuỗi, không dùng Intl currency), giờ không đệm số 0 ("6:00"), ngày dd/MM/yyyy theo Asia/Ho_Chi_Minh, đầu vào rỗng/sai → "—". Cập nhật: [[trang-thai-code]].

## [2026-12-05] ingest | N-15 Router tách theo bề mặt + chế độ sáng/tối
Nguồn: `.specify/specs/N-15/`, code `app/fe` (`src/router/{customer,admin,kds}.ts`, `src/lib/theme.ts`, `ThemeToggle.vue`, script chống nháy trong `index.html`). Quy ước: thêm route của bề mặt nào chỉ sửa file của bề mặt đó. Cập nhật [[trang-thai-code]].

## [2026-12-05] ingest | N-08 Migration brand_settings, branches
Nguồn: `.specify/specs/N-08/` (spec, plan, research, data-model, tasks, quickstart, evidence), code `app/be` (`database/migrations/2026_12_05_000003_create_brand_settings_table.rs`, `..._000004_create_branches_table.rs`, `tests/brand_settings_and_branches.rs`). Kết luận: 2 bảng đúng cột mục 8 của `docs/nghiep-vu.md`; `opening_hours`/`holidays` JSON tự do (cấu trúc do B-05 quy định); `code` chi nhánh unique thô (B-03 validate dạng URL); `auto_confirm` default false, `ordering_enabled` default true, `status` enum active/paused/closed default active; không seed sẵn bản ghi `brand_settings` (thuộc B-01/N-11). Migration framework tiến-only, không có `migrate:rollback`; FR-006 (hoàn tác/chạy lại) xác minh bằng `migrate:fresh`. Cập nhật: [[trang-thai-code]], [[mo-hinh-du-lieu]].

## [2026-12-05] ingest | N-09 Migration users, user_branches
Nguồn: `.specify/specs/N-09/` (spec, plan, research, data-model, tasks, quickstart, evidence), code `app/be` (migration `..._000005_alter_users_add_role_phone_active.rs`, `..._000006_create_user_branches_table.rs`, `src/models/user.rs`, `tests/users_and_user_branches.rs`). Kết luận: mở rộng bảng users của spike (không tạo trùng), phone/email nullable unique, role enum default staff, active default true; user_branches unique (user_id, branch_id), cascade delete; model User dùng `#[default]` cho role/active. Cập nhật: [[trang-thai-code]], [[mo-hinh-du-lieu]].

## [2026-12-05] ingest | N-16 Layout khách (theo prototype)
Nguồn: `.specify/specs/N-16/` (spec, plan, tasks, evidence), code `app/fe` (`layouts/CustomerLayout.vue`, `layouts/useCustomerShell.ts`, `components/customer/CustomerFooter.vue`, `ThemeToggle.vue` prop `compact`, `router/customer.ts`). Quy ước: route khách mới thêm vào `children` của route cha `/m`; thanh dưới dùng `<CustomerFooter>` với `Teleport defer` (không defer thì đích chưa mount); khung tối đa 420 px căn giữa ở từ 768 px. Cập nhật [[trang-thai-code]].

## [2026-12-05] ingest | N-20 CI frontend
Nguồn: `.specify/specs/N-20/`, code `.github/workflows/fe.yml`. Workflow chạy trên PR đụng `app/fe/**`: npm ci, oxlint, eslint (không `--fix`), `npm run build` (gồm vue-tsc), `npx vitest run`; Node 24, cache npm, hủy lượt cũ. Chưa kiểm chứng trên Actions thật. Cập nhật: [[trang-thai-code]].

## [2026-12-05] ingest | N-18 Layout KDS toàn màn hình
Nguồn: `.specify/specs/N-18/`, code `app/fe` (`src/layouts/KdsLayout.vue`, `src/router/kds.ts`). Layout ép nền tối bằng class `dark` ở gốc, chữ lớn; `/kds` là route con của layout. Cập nhật [[trang-thai-code]].

## [2026-12-05] ingest | N-17 Layout quản trị
Nguồn: `.specify/specs/N-17/`, code `app/fe` (`components/admin/AdminLayout.vue`, `lib/admin-nav.ts`, `router/admin.ts`). Quy ước: thanh bên cố định từ 768px, drawer dưới đó; mục điều hướng chưa có route hiển thị mờ; chưa lọc theo vai trò (chờ A-03). Cập nhật [[trang-thai-code]].

## [2026-12-05] ingest | N-13 api.ts đọc lỗi + lỗi theo trường
Nguồn: `.specify/specs/N-13/` (spec, plan, research, tasks, evidence), code `app/fe/src/lib/api.ts`, `formErrors.ts`, `FieldError.vue`. Kết luận: giữ chữ ký `ApiError(status, message)` cũ, thêm `code`/`errors`; không thêm thư viện form; chưa gắn vào màn nào. Cập nhật: [[kien-truc-cong-nghe]], [[trang-thai-code]].

## [2026-12-05] ingest | N-21 API cấp URL tải ảnh lên + xác nhận ảnh
Nguồn: `.specify/specs/N-21/` (spec, plan, tasks, evidence), code `app/be/src/http/handlers/uploads.rs`, `src/routes/web.rs`, `tests/uploads.rs`. Kết luận: route đặt nhóm `web` vì `/api/*` không có session; key do server sinh, confirm kiểm byte đầu + dung lượng thật và xóa file sai; chưa phân quyền vai trò, chưa nén (N-22). Cập nhật: [[luu-tru-file]], [[trang-thai-code]].

## [2026-12-05] ingest | N-19 CI backend
Nguồn: `.specify/specs/N-19/`, code `.github/workflows/be-ci.yml`, `app/be/CLAUDE.md`. Workflow chuyển từ `app/be/.github` (không được GitHub đọc) lên gốc repo; fmt + clippy `-D warnings` + test trên MySQL 8. Lần chạy CI thật đầu tiên lỗi ở test `brand_settings_and_branches` (đọc tên cột qua `information_schema` phân biệt hoa/thường giữa MariaDB cục bộ và MySQL 8.4 thật); sửa dùng `AnyConnection::schema().has_columns()` cross-dialect của framework, không phụ thuộc cách driver trả tên cột. Cập nhật [[trang-thai-code]].

## [2026-12-05] ingest | A-01 Đăng nhập, đăng xuất, thông tin người đang đăng nhập
Nguồn: `.specify/specs/A-01/` (spec, plan, research, tasks, quickstart, evidence), code `app/be/src/models/user.rs`, `src/http/handlers/auth.rs`, `src/app.rs`, `src/http/error.rs`, `tests/auth.rs`. Kết luận: đăng nhập bằng phone hoặc email qua provider `Accounts` lọc `active`; lỗi chung `invalid_credentials` 422; route giữ ở nhóm `web` (plan ban đầu đề xuất `/api/auth` là sai vì `api` không có session); băm bcrypt cost 12 thay vì argon2. Tạo page mới [[dang-nhap-va-phien]]. Cập nhật: [[trang-thai-code]], [[kien-truc-cong-nghe]], [[vai-tro-va-quyen]], [[lo-trinh-trien-khai]], [[index]].

## [2026-12-05] ingest | N-10 Migration audit_logs + hàm ghi nhật ký
Nguồn: `.specify/specs/N-10/` (spec, plan, research, data-model, tasks, evidence), code `app/be/src/audit.rs`, migration `..._000007_create_audit_logs_table.rs`, `tests/audit_logs.rs`. Kết luận: FK nullable `null_on_delete` để giữ nhật ký; `before`/`after` là từ khóa dành riêng cần backtick; chỉ ghi thêm, chưa có API xem. Cập nhật [[mo-hinh-du-lieu]], [[trang-thai-code]].

## [2026-12-05] ingest | N-11 Seeder mẫu
Nguồn: `.specify/specs/N-11/` (spec, plan, tasks, evidence), code `app/be/database/seeders/` (`mod.rs`, `branches.rs`, `users.rs`), `tests/seeders.rs`. Kết luận: 1 `brand_settings`, 2 chi nhánh `sora-q1`/`sora-q3` (`auto_confirm=false`), 4 user `owner|manager|staff|kitchen@sora.test` (mật khẩu mẫu `password`, chỉ dev/test, băm bcrypt), phân công manager→cả 2 chi nhánh, staff/kitchen→`sora-q1`, owner không phân công; seed dùng query builder trực tiếp (không tạo model mới) để giữ phạm vi nhỏ. Đã kiểm chứng thật: `cargo test --test seeders` (3 test) và `cargo run -- migrate:fresh --seed` + `db:seed` lần hai không tạo trùng, trên MariaDB cục bộ (user `sora`, DB `sora_restaurant_test`/`sora_restaurant`). Cập nhật: [[trang-thai-code]].

## [2026-12-05] ingest | N-22 Nén ảnh WebP ≤ 300 KB, cắt vuông
Nguồn: `.specify/specs/N-22/`, code `app/be/src/services/images.rs`, `handlers/uploads.rs`, `tests/uploads.rs`. Kết luận: nén đồng bộ trong confirm, lossy qua libwebp (image chỉ lossless), cạnh tối đa 1200 px, WebP nhỏ giữ nguyên; path trả về đổi đuôi `.webp`. Cập nhật: [[luu-tru-file]], [[trang-thai-code]].

## [2026-12-05] ingest | N-23 Component tải ảnh dùng chung
Nguồn: `.specify/specs/N-23/` (spec, plan, tasks, evidence), code `app/fe/src/components/ImageUploader.vue`, `src/lib/imageUpload.ts`. Dùng XHR cho bước PUT vì fetch không có tiến độ upload; logic tách khỏi giao diện để test. Cập nhật [[luu-tru-file]], [[trang-thai-code]].

## [2026-12-05] ingest | A-03 Màn đăng nhập + store phiên + chặn route
Nguồn: `.specify/specs/A-03/` (spec, plan, tasks, evidence), code `app/fe/src/stores/auth.ts`, `router/guard.ts`, `router/auth.ts`, `views/LoginView.vue`, `components/LogoutButton.vue`, `lib/api.ts`. Kết luận: phiên giữ ở cookie, FE chỉ giữ `user` trong Pinia và khôi phục bằng `/auth/me`; guard chặn `/admin` và `/kds`, `redirect` chỉ nhận đường dẫn nội bộ; 401 giữa chừng xóa store qua `setUnauthorizedHandler`; logout luôn xóa store. Cập nhật [[dang-nhap-va-phien]], [[trang-thai-code]].

## [2026-12-05] ingest | A-04 Middleware kiểm vai trò
Nguồn: `.specify/specs/A-04/` (spec, plan, research, tasks, evidence), code `app/be/src/http/middleware/roles.rs`, `routes/web.rs`, `tests/roles.rs`. Middleware có tham số `require_roles(&'static [Role])`, 401 chưa đăng nhập / 403 sai vai trò, uploads chỉ Owner + Manager. Tạo [[kiem-vai-tro]]; cập nhật [[dang-nhap-va-phien]], [[luu-tru-file]], [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | A-02 Giới hạn số lần đăng nhập sai
Nguồn: `.specify/specs/A-02/` (spec, plan, research, tasks, contracts, evidence), code `app/be/src/http/handlers/auth.rs`, `src/http/error.rs`, `tests/auth_throttle.rs`, `docs/yeu-cau-phi-chuc-nang.md`. Kết luận: `rate_limit` check/hit/clear với 2 khóa (login+IP 5 lần, IP 20 lần, trả dần trong 15 phút — token bucket); 429 `too_many_requests` kèm số giây và `Retry-After` (bỏ "giới hạn đã biết" của N-12). Cập nhật [[dang-nhap-va-phien]], [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | A-05 Helper kiểm chi nhánh được giao
Nguồn: `.specify/specs/A-05/` (spec, plan, research, tasks, evidence), code `app/be/src/http/middleware/branches.rs`, `handlers/auth.rs`, `routes/web.rs`, `tests/branches_access.rs`, `docs/yeu-cau-phi-chuc-nang.md`. Owner mọi chi nhánh (404 nếu không tồn tại), người khác chỉ chi nhánh được giao (403, không lộ tồn tại), kiểm mỗi yêu cầu; `branch_scope` cho danh sách; endpoint `GET /auth/branches/{branch}`. Tạo [[kiem-chi-nhanh]]; cập nhật [[kiem-vai-tro]], [[vai-tro-va-quyen]], [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | A-06 Chọn chi nhánh làm việc
Nguồn: `.specify/specs/A-06/` (spec, plan, tasks, evidence), code `app/fe/src/stores/auth.ts`, `router/guard.ts`, `router/branch.ts`, `views/BranchSelectView.vue`, `components/BranchSwitcher.vue`. Kết luận: lựa chọn lưu sessionStorage, chọn lại mỗi lần đăng nhập; owner không bị bắt buộc; chỉ FE. Cập nhật [[dang-nhap-va-phien]], [[trang-thai-code]].

## [2026-12-05] ingest | B-01 API đọc/sửa thông tin thương hiệu
Nguồn: `.specify/specs/B-01/` (spec, plan, tasks, evidence), code `app/be/src/http/handlers/brand.rs`, `routes/api/brand.rs`, `routes/web.rs`, `tests/brand.rs`, `docs/nghiep-vu.md` mục 4.6. Đọc công khai `GET /api/brand`, sửa `PUT /brand` chỉ Owner (thay toàn bộ, upsert một bản ghi). Tạo [[api-thuong-hieu]]; cập nhật [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | C-01 Migration categories + API danh mục
Nguồn: `.specify/specs/C-01/` (spec, plan, research, data-model, contracts, tasks, evidence), code `app/be/database/migrations/..._create_categories_table.rs`, `src/services/categories.rs`, `src/http/handlers/categories.rs`, `routes/web.rs`, `tests/categories.rs`. Chỉ Owner, danh mục chung, xóa mềm, khung giờ chuỗi HH:MM, 409 khi còn món (chờ C-03 nối bảng món). Tạo [[danh-muc-menu]]; cập nhật [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | A-07 API danh sách / tạo / sửa nhân viên
Nguồn: `.specify/specs/A-07/` (spec, plan, research, contracts, tasks, evidence), code `app/be/src/http/handlers/users.rs`, `routes/web.rs`, `tests/staff_accounts.rs`, `docs/yeu-cau-phi-chuc-nang.md`. Page mới [[api-nhan-vien]]; cập nhật index, trạng thái code, lộ trình.

## [2026-12-05] ingest | B-02 Màn thông tin thương hiệu
Nguồn: `.specify/specs/B-02/` (spec, plan, tasks, evidence), code `app/fe/src/views/admin/BrandView.vue`, `lib/brand.ts`, `router/admin.ts`, `router/guard.ts`, `lib/admin-nav.ts`, `docs/nghiep-vu.md` mục 4.6. Màn `/admin/brand` chỉ Owner. Cập nhật [[api-thuong-hieu]], [[trang-thai-code]], [[lo-trinh-trien-khai]], index.

## [2026-12-05] ingest | A-08 Quy tắc Manager và trạm bếp
Nguồn: `.specify/specs/A-08/`, code `users.rs`, `tests/staff_accounts.rs`, `docs/yeu-cau-phi-chuc-nang.md`. Cập nhật [[api-nhan-vien]], index, trạng thái code, lộ trình.

## [2026-12-05] ingest | B-03 API danh sách / tạo / sửa chi nhánh
Nguồn: `.specify/specs/B-03/` (spec, plan, tasks, evidence), code `app/be/src/http/handlers/branches.rs`, `src/services/branches.rs`, `routes/web.rs`, `tests/branches.rs`, `docs/nghiep-vu.md` mục 4.6. Tạo [[api-chi-nhanh]]; cập nhật index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | A-09 API khóa/mở tài khoản, đặt lại mật khẩu
Nguồn: `.specify/specs/A-09/` (spec, plan, research, contracts, tasks, evidence), code `app/be/src/http/handlers/users.rs`, `routes/web.rs`, `tests/staff_status.rs`, `docs/yeu-cau-phi-chuc-nang.md`. Cập nhật [[api-nhan-vien]], index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] update | Lộ trình: thêm hạng mục xử lý việc còn treo
Nguồn: `docs/lo-trinh.md`. Thêm A-12 (thu hồi phiên khi khóa/đặt lại mật khẩu, đóng lệch spec FR-003 của A-09), A-13 (chốt ngưỡng khóa đăng nhập sai + bộ đếm dùng chung, từ A-02), A-14 và B-10 (ảnh bằng chứng giao diện trên backend thật cho A-06, B-02); C-03 thêm tiêu chí nối `count_items` của C-01 vào bảng món thật. Chưa thay đổi gì ở [[lo-trinh-trien-khai]] vì các mã mới không nằm trong mốc M1–M4.

## [2026-12-05] ingest | D-01 Migration areas + API
Nguồn: `.specify/specs/D-01/` (spec, plan, research, data-model, contracts, tasks, evidence), code `areas.rs` (handler, service), migration `000009`, `tests/areas.rs`, `docs/nghiep-vu.md` mục 8. Tạo [[api-khu-vuc]]; cập nhật [[mo-hinh-du-lieu]], index, [[trang-thai-code]].

## [2026-12-05] ingest | C-03 Migration menu_items + model
Nguồn: `.specify/specs/C-03/` (spec, plan, research, data-model, tasks, evidence), code `database/migrations/2026_12_05_000009_create_menu_items_table.rs`, `src/services/menu_items.rs`, `services/categories.rs`, `tests/menu_items.rs`. Tạo [[mon-an-menu]]; cập nhật [[danh-muc-menu]], index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | B-05 Hàm is_open + giờ mở cửa tiếp theo
Nguồn: `.specify/specs/B-05/` (spec, plan, tasks, evidence), code `app/be/src/services/opening_hours.rs`, `tests/opening_hours.rs`, `docs/nghiep-vu.md`. Tạo [[gio-mo-cua]]; cập nhật index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | A-10 Màn danh sách nhân viên
Nguồn: `.specify/specs/A-10/` (spec, plan, tasks, evidence), code `app/fe/src/views/admin/StaffListView.vue`, `lib/staff.ts`, `router/admin.ts`, `router/guard.ts`, `lib/admin-nav.ts`. Cập nhật [[api-nhan-vien]], index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | A-11 Form nhân viên, khóa, đặt lại mật khẩu
Nguồn: `.specify/specs/A-11/` (spec, plan, tasks, evidence), code `app/fe/src/lib/staff.ts`, `components/admin/Staff{Form,Confirm,Password}Dialog.vue`, `views/admin/StaffListView.vue`. Cập nhật [[api-nhan-vien]], index, [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] ingest | Batch B-04, A-14 (kèm trạng thái A-12, A-13)
Nguồn: wiki-note của `feature/B-04`, `feature/A-14`, `feature/A-12`, `feature/A-13`. Cập nhật [[api-chi-nhanh]], index, [[trang-thai-code]], [[lo-trinh-trien-khai]]. A-12 và A-13 chưa đánh xong (PR chờ duyệt).

## [2026-12-05] update | A-13 chốt giữ ngưỡng khóa đăng nhập
Chủ dự án xác nhận giữ nguyên ngưỡng; A-13 tính là xong. Cập nhật [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-05] update | A-12 xong
Test thu hồi phiên qua trên DB cục bộ và CI. Cập nhật [[trang-thai-code]], [[lo-trinh-trien-khai]]. Ghi chú: lỗi `cargo fmt` của `auth_throttle.rs` (từ A-13) đã sửa kèm PR này.

## [2026-12-05] ingest | Batch B-06, C-02, C-04, D-03
Nguồn: wiki-note của `feature/B-06`, `feature/C-02`, `feature/C-04`, `feature/D-03`. Cập nhật [[trang-thai-code]], [[lo-trinh-trien-khai]].

## [2026-12-06] ingest | Batch B-07, C-09, D-02, F-02
Nguồn: wiki-note của `feature/B-07`, `feature/C-09`, `feature/D-02`, `feature/F-02`. Tạo [[nhom-tuy-chon]], [[quet-qr-mo-phien]]; cập nhật [[api-chi-nhanh]] (B-07), [[api-khu-vuc]] (D-02), [[menu-va-da-chi-nhanh]]/[[mo-hinh-du-lieu]] (C-09), [[ban-va-qr]]/[[luong-khach-goi-mon]] (F-02), index, [[trang-thai-code]], [[lo-trinh-trien-khai]]. Đánh ✅ 4 hạng mục trong `docs/lo-trinh.md`. Ghi chú: routes làn C (C-09) đăng ký ở `routes/web.rs`, không phải `routes/api/menu.rs` như mô tả lý thuyết trong `app/be/AGENTS.md`.

## [2026-12-06] ingest | Batch B-08, D-06, G-01, RT-01
Nguồn: wiki-note của `feature/B-08`, `feature/D-06`, `feature/G-01`, `feature/RT-01`. Tạo [[goi-nhan-vien]]; cập nhật [[api-chi-nhanh]] (B-08), [[ban-va-qr]] (D-06), [[luong-khach-goi-mon]] (G-01), [[thoi-gian-thuc]] (RT-01, nay có 2 kênh ủy quyền thật), index, [[trang-thai-code]], [[lo-trinh-trien-khai]]. Đánh ✅ 4 hạng mục trong `docs/lo-trinh.md`.

## [2026-12-06] ingest | Batch C-06, D-05, H-01
Nguồn: wiki-note của `feature/C-06`, `feature/D-05`, `feature/H-01`. Cập nhật [[trang-thai-code]] (mục batch 3), [[lo-trinh-trien-khai]], [[mo-hinh-du-lieu]] (H-01), index (nguồn đã ingest). Ghi chú: C-06 và D-05 là FE nên không có mục riêng trong mô hình dữ liệu; chờ merge PR #76, #77, #78 để xác nhận.

## [2026-12-06] ingest | Batch C-11, E-05, F-03
Nguồn: wiki-note của `feature/C-11`, `feature/E-05`, `feature/F-03`. Cập nhật [[nhom-tuy-chon]] (C-11), [[quet-qr-mo-phien]] (F-03), [[mo-hinh-du-lieu]] và [[menu-va-da-chi-nhanh]] (E-05: `branch_item_overrides.sold_out` thay `status`, khớp docs/nghiep-vu.md mục 8 đã sửa ở nhánh feature/E-05), index, [[trang-thai-code]], [[lo-trinh-trien-khai]]. Đánh ✅ 3 hạng mục và tick checklist mục 10 trong `docs/lo-trinh.md`. Chờ merge PR #80, #81, #82.

## [2026-12-06] ingest | Batch B-09, E-03, H-06
Nguồn: wiki-note của `feature/B-09`, `feature/H-06`. Cập nhật [[api-chi-nhanh]] (B-09), [[luong-khach-goi-mon]] (H-06), [[trang-thai-code]], [[lo-trinh-trien-khai]]. Đánh ✅ 2 hạng mục trong `docs/lo-trinh.md`. E-03 (PR #86) cũng đánh ✅ sau khi test cục bộ và CI qua. Chờ merge PR #85, #86, #87.

## [2026-12-06] ingest | Batch C-07, E-10, RT-03
Nguồn: wiki-note của `feature/C-07`, `feature/RT-03`. Cập nhật [[thoi-gian-thuc]], [[trang-thai-code]], [[lo-trinh-trien-khai]]; đánh ✅ 2 hạng mục và tick checklist mục 10 trong `docs/lo-trinh.md`. E-10 (PR #91) đã chạy lại test và đạt. Chờ merge PR #89, #90.

## [2026-12-06] ingest | Batch C-10, E-02, E-11
Nguồn: wiki-note của `feature/C-10`, `feature/E-02`, `feature/E-11`. Cập nhật [[trang-thai-code]]; đánh ✅ 3 hạng mục và tick checklist mục 10 trong `docs/lo-trinh.md`.

## [2026-12-07] ingest | Batch E-13, C-15, F-04
Nguồn: wiki-note của `feature/E-13`, `feature/C-15`, `feature/F-04`. E-13 sửa race condition `branch_item_prices::update` (ghi nguyên tử `ON DUPLICATE KEY UPDATE`), phát hiện bug `db::table().upsert()` của laravel-rust 0.1.6 dưới tải đồng thời. C-15 thêm nhân bản món menu chung, phát hiện phụ lỗ hổng CORS (`menu/*` thiếu trong `cors.rs`, chưa sửa). F-04 thêm type + dữ liệu giả FE `customerMenu.ts` cho menu khách. Cập nhật [[menu-va-da-chi-nhanh]], [[mon-an-menu]], [[kien-truc-cong-nghe]], [[trang-thai-code]]; đánh ✅ 3 hạng mục và tick checklist mục 10 trong `docs/lo-trinh.md`.

## [2026-12-08] ingest | Batch F-05, D-07, E-04
Nguồn: wiki-note của `feature/F-05`, `feature/D-07`, `feature/E-04`. F-05 đầu trang menu khách (dữ liệu giả), D-07 tải QR PNG/SVG + đổi QR (thêm dependency `qrcode`), E-04 UI giá riêng chi nhánh. Cập nhật [[trang-thai-code]]; đánh ✅ 3 hạng mục trong lộ trình. Ngoài batch: lỗ hổng CORS ghi ở [[mon-an-menu]] đã được sửa (PR #120, #122).

## [2026-12-09] ingest | Batch E-14, F-06, F-10
Nguồn: wiki-note của `feature/E-14`, `feature/F-06`, `feature/F-10`. E-14 chống audit trùng ở `branch_item_prices::destroy`, F-06 thanh danh mục dính, F-10 hàm giá dòng và khóa gộp dòng giỏ. Cập nhật [[trang-thai-code]]; đánh ✅ 3 hạng mục trong lộ trình.

## [2026-12-09] ingest | Batch F-07, F-11, R-01
Nguồn: wiki-note của `feature/F-07`, `feature/F-11`, `feature/R-01`. F-07 thẻ/danh sách món khách, F-11 store giỏ (localStorage), R-01 API doanh thu theo ngày. Cập nhật [[trang-thai-code]]; đánh ✅ 3 hạng mục trong lộ trình.

## [2026-12-09] ingest | Batch F-08, F-12, H-02
Nguồn: wiki-note của `feature/F-08`, `feature/F-12`, `feature/H-02`. F-08 tìm món bỏ dấu, F-12 màn giỏ hàng, H-02 hàm định giá giỏ ở server. Cập nhật [[trang-thai-code]], `index.md` và `docs/lo-trinh.md`.

## [2026-12-09] ingest | Batch F-09, E-06, R-02

Gộp wiki-note của 3 hạng mục FE chạy song song:
- **F-09**: bảng chi tiết món (biến thể/topping/ghi chú/SL), PR #139.
- **E-06**: màn `/admin/sold-out` báo hết món nhanh, PR #140.
- **R-02**: màn `/admin/reports` doanh thu theo ngày, PR #141.

Cập nhật: `trang-thai-code.md`, `index.md`, `docs/lo-trinh.md`.

## [2026-12-10] ingest | Batch RT-02, R-04, Q-03

Gộp wiki-note của 3 hạng mục BE chạy song song:
- **RT-02**: kênh private `user.{id}`, PR #143.
- **R-04**: API top món bán chạy / bán ế, PR #145.
- **Q-03**: API đổi giá chung kèm chi nhánh giữ giá riêng (BR-13), PR #144.

Cập nhật: `trang-thai-code.md`, `thoi-gian-thuc.md`, `index.md`, `docs/lo-trinh.md`.

## [2026-12-10] ingest | Batch E-12, R-03, Q-04

Gộp wiki-note của 3 hạng mục chạy song song:
- **E-12**: cờ `reopen_next_day` + job mở bán lại 00:00 giờ VN, PR #149.
- **R-03**: doanh thu gom theo ngày/tuần/tháng, PR #148.
- **Q-04**: màn xác nhận đổi giá chung BR-13 ở form món, PR #147.

Cập nhật: `trang-thai-code.md`, `index.md`, `docs/lo-trinh.md`.

## [2026-12-10] ingest | Batch H-03, R-05, Q-05

Gộp wiki-note của 3 hạng mục chạy song song:
- **H-03**: endpoint gửi lượt gọi (idempotency, BR-17, auto_confirm), PR #152.
- **R-05**: màn top món (FE), PR #151.
- **Q-05**: API sửa giá hàng loạt + xem trước, PR #153.

Cập nhật: `trang-thai-code.md`, `index.md`, `docs/lo-trinh.md`.

## [2026-12-10] ingest | Batch H-04, R-08, Q-06

Gộp wiki-note của 3 hạng mục chạy song song:
- **H-04**: màn xác nhận gửi đơn (FE), PR #157.
- **R-08**: xuất CSV doanh thu (BE), PR #158.
- **Q-06**: màn sửa giá hàng loạt + xem trước (FE), PR #156.

Cập nhật: `trang-thai-code.md`, `index.md`, `docs/lo-trinh.md`.

## 2026-12-11 — Batch H-05 (+ B-11, Q-02 chưa ✅)

- **H-05**: xử lý lỗi hết món / đổi giá (FE), PR #166.
- **B-11**: PR #164, chưa ✅ (chưa chạy thử docker). **Q-02**: PR #165, chưa ✅ (thiếu endpoint BE).

Cập nhật: `trang-thai-code.md`, `index.md`, `docs/lo-trinh.md`.

## 2026-12-12 — Batch C-12, S-09, E-07
- **C-12**: nhóm tùy chọn trong form món (FE), PR #170.
- **S-09**: UI đóng/mở lại bàn (FE), PR #169, giả định hợp đồng S-07/S-08.
- **E-07**: BE hết tùy chọn theo chi nhánh, PR #168, CI xanh.

## 2026-12-12 — Batch S-01, G-02, E-08
- **S-01**: API lượt chờ xác nhận + xác nhận (BE), PR #173.
- **G-02**: nút gọi nhân viên (FE), PR #174.
- **E-08**: hết tùy chọn trong màn báo hết món, PR #172, CI xanh.

## 2026-12-14 — Batch S-07, S-02, F-13
- **S-07**: API đóng bàn (BE), PR #178, có thêm `?force=true`.
- **S-02**: màn lượt chờ xác nhận (FE), PR #177.
- **F-13**: ngoài giờ mở cửa / khung giờ món (FE), PR #176.

## 2026-12-14 — Batch S-08, H-07, S-11
- **S-08**: API mở lại phiên (BE), PR #180.
- **H-07**: trang Đơn của bàn (FE), PR #181.
- **S-11**: màn Chờ bưng (FE), PR #182, giả định hợp đồng S-10.

## 2026-12-14 — Batch S-12, S-13, H-09
- **S-12**: API sơ đồ bàn (BE), PR #184.
- **S-13**: màn sơ đồ bàn (FE), PR #186, đã khớp hợp đồng S-12.
- **H-09**: trang Cảm ơn quý khách (FE), PR #185.

## 2026-12-14 — Batch S-16, S-17, D-08
- **S-16**: API chuyển bàn (BE), PR #189.
- **S-17**: UI chuyển bàn (FE), PR #190, khớp hợp đồng S-16.
- **D-08**: in hàng loạt standee A6 (FE), PR #188.

## 2026-12-14 — Batch C-14, S-18, RT-12
- **C-14**: kéo thả sắp thứ tự (FE), PR #192.
- **S-18**: API gộp bàn (BE), PR #194.
- **RT-12**: đồng bộ lại dữ liệu sau khi nối lại (FE), PR #193.

## 2026-12-15 — Batch S-19, S-20, K-01
- **S-19**: UI gộp bàn (FE), PR #196, khớp hợp đồng S-18.
- **S-20**: job phiên mở quá lâu (BE), PR #197.
- **K-01**: API món cần làm theo trạm (BE), PR #198.

## 2026-12-15 — Batch K-02, S-03, S-14
- **K-02**: màn KDS thẻ theo lượt gọi (FE), PR #200.
- **S-03**: API sửa lượt gọi trước khi xác nhận (BE), PR #202.
- **S-14**: mở bàn thủ công (BE+FE), PR #201.

## 2026-12-15 — Batch S-04, K-03, K-06
- **S-04**: UI sửa lượt gọi (FE), PR #205, khớp hợp đồng S-03.
- **K-03**: API chuyển món sang Sẵn sàng và hoàn tác (BE), PR #206.
- **K-06**: chế độ gộp món trên KDS (FE), PR #204.

## 2026-12-19 — Batch B-10, C-08
- **B-10**: bằng chứng UI `/admin/brand` trên BE thật (390/820/1280 px, 15 ảnh ở `.specify/specs/B-02/evidence/`), ghi lỗi L1–L4 ở `.specify/specs/B-10/evidence/loi-phat-hien.md`, PR #209.
- **C-08**: gắn ảnh vào món (BE+FE) — cột `menu_items.image_url`, validate URL, `ImageUploader` trong form món, PR #210.

## 2026-12-19 — Batch B-11, C-16, D-09
- **B-11**: xác minh T007 thật với Docker Kiri + trình duyệt (logo lên Garage, hiển thị qua web endpoint 3902), PR #213.
- **C-16**: áp dụng món mới cho tất cả/một số chi nhánh (BE `branch_ids` + FE), PR #215.
- **D-09**: QR chung chi nhánh chỉ xem menu — API công khai, trang `/m/b/:branchCode`, nút tải QR chi nhánh, PR #214.

## 2026-12-19 — Batch E-09, H-08, S-05
- **E-09**: khung giờ bán riêng chi nhánh (BE API + FE), PR #219.
- **H-08**: khách tự hủy món Chờ xác nhận (BE API + nút FE), PR #218.
- **S-05**: API hủy món phía nhân viên (BE, BR-09), PR #217.

## 2026-12-19 — Batch S-06, S-10, S-15
- **S-06**: UI hủy món + chọn lý do (FE, `/admin/orders` + `/kds`), PR #223.
- **S-10**: API Chờ bưng + đánh dấu Đã phục vụ (BE), PR #221.
- **S-15**: thêm món hộ khách (`source = staff`, BE + FE), PR #222.

## 2026-12-19 — Batch K-04, K-05, G-03
- **K-04**: chuyển trạng thái món/thẻ + Hoàn tác 10 giây trên màn KDS (FE), PR #225.
- **K-05**: thẻ KDS quá ngưỡng đổi màu — endpoint ngưỡng cho nhóm quyền KITCHEN + FE (BE + FE), PR #226.
- **G-03**: API staff tiếp nhận/xử lý yêu cầu + màn `/admin/service-requests` + bàn nhấp nháy trên sơ đồ bàn (BE + FE), PR #227.
- Cập nhật page: `xu-ly-don-va-kds.md`, `goi-nhan-vien.md`, `api-chi-nhanh.md`, `ban-va-qr.md`, `trang-thai-code.md`, `index.md`.

## 2026-12-19 — Batch RT-04, RT-05, RT-06
- **RT-04**: sự kiện `order.batch.created` trên `branch.{id}.service` → màn "Đơn chờ xác nhận" tải lại (BE + FE), PR #229.
- **RT-05**: sự kiện `OrderBatchConfirmed`/`OrderItemCancelled` trên `branch.{id}.kitchen` → KDS tải lại (BE + FE), PR #231.
- **RT-06**: sự kiện `OrderItemStatusChanged` trên `session.{token}` → trang "Đơn của bàn" cập nhật tại chỗ (BE + FE), PR #230.
- Cập nhật page: `thoi-gian-thuc.md`, `xu-ly-don-va-kds.md`, `luong-khach-goi-mon.md`, `trang-thai-code.md`, `index.md`.

## 2026-12-19 — Batch RT-07, R-06, P-02
- **RT-07** (PR #235, BE+FE): `TableSessionClosed` (đóng bàn, tự đóng BR-11) và `TableSessionMoved` phát sau commit trên `session.{token}`; `SessionChannel.vue` ở `CustomerLayout` cho mọi trang khách. Trang con dùng chung kênh chỉ `stopListening`, không `leaveChannel`. `GET /customer/sessions/{token}/orders` thêm `session.table_id|table_name|merged_table_ids`. Chưa có sự kiện gộp bàn/mở lại phiên; khách ở bàn đã gộp không đổi theo bàn chính.
- **R-06** (PR #233, BE+FE): `GET /branches/{branch}/reports/cancellations?from&to&page` (Owner/Manager), màn `/admin/reports/cancellations` (ai, chi nhánh, lúc nào, lý do, giá trị; 50 dòng/trang). Đóng bàn cưỡng bức ghi người hủy, `cancelled_at`, lý do "Đóng bàn". Toàn chuỗi để R-09; chưa lọc theo người/lý do, chưa xuất CSV.
- **P-02** (PR #234, BE): `GET|POST /branches/{branch}/own-items`, `PUT .../{id}`, `POST .../{id}/submit` (Owner/Manager chi nhánh được giao); chỉ sửa/gửi món Nháp hoặc Từ chối (409). Menu hiệu lực (menu khách, giỏ, gửi đơn) và top món chỉ lấy món riêng `approved`. P-04 cần ghi vào bản `item_approvals` mới nhất và xóa cache menu.
- Cập nhật page: `thoi-gian-thuc.md`, `luong-khach-goi-mon.md`, `bao-cao.md`, `mon-rieng-va-duyet.md`, `trang-thai-code.md`, `lo-trinh-trien-khai.md`, `index.md`.

## 2026-12-20 — Batch R-07, P-04
- **R-07** (PR #237, BE+FE): `GET /branches/{branch}/reports/service-times?from&to` (Owner/Manager), màn `/admin/reports/service-times`. Tính theo dòng món `served` (mọi phiên, không nhân số lượng), lọc ngày phục vụ giờ VN (mặc định 7 ngày, tối đa 92); dòng thiếu mốc không tính vào chặng đó; đơn tự xác nhận có chặng xác nhận = 0. Chưa chia theo ngày/trạm, chưa xuất CSV.
- **P-04** (PR #238, BE): `POST /branches/{branch}/own-items/{id}/approve|reject` (chỉ Owner, chỉ món Chờ duyệt, sai trạng thái 409 `item_not_pending`); lý do từ chối bắt buộc ≤ 500 ký tự; duyệt kiểm lại luật món; ghi bản `item_approvals` mới nhất, audit, xóa cache menu. Chưa có API hàng chờ toàn chuỗi (P-05); `approve` chưa áp `proposed` cho bản sửa món đã duyệt (P-07).
- Cập nhật page: `bao-cao.md`, `mon-rieng-va-duyet.md`, `trang-thai-code.md`, `lo-trinh-trien-khai.md`, `index.md`.

## 2026-12-21 — RT-08
- **RT-08** (PR #239 + #242, BE+FE): `MenuChanged` trên `branch.{id}.menu`; menu chi nhánh, menu tại bàn, giỏ, xác nhận cập nhật ngay (BR-01). Menu trả `option_groups`; server chặn tùy chọn hết tại chi nhánh. Đầu trang menu (giờ mở cửa, thông báo) còn dữ liệu giả.

## 2026-12-21 — Batch RT-09, P-05, R-09
- **RT-09**: âm thanh khi có lượt gọi mới (FE), PR #244.
- **P-05**: màn Owner duyệt món chờ duyệt (FE), PR #243.
- **R-09**: doanh thu toàn chuỗi (BE+FE), PR #245.

## 2026-12-22 — Batch RT-11, P-06, P-03
- **RT-11**: sự kiện gọi nhân viên + món sẵn sàng (BE+FE), PR #249.
- **P-06**: test menu khách chỉ lấy món riêng đã duyệt, PR #247.
- **P-03**: màn món riêng của chi nhánh (FE), PR #248.

## 2026-12-24 — Batch RT-10, R-10, P-08
- **RT-10**: nhắc lượt gọi chờ quá 3 phút (FE), PR #253.
- **R-10**: so sánh chi nhánh cạnh nhau trên báo cáo toàn chuỗi (FE), PR #252.
- **P-08**: thông báo món chờ duyệt / kết quả duyệt qua kênh user.{id} (BE+FE), PR #254.

## 2026-12-25 — Q-07
- **Q-07**: API đọc lịch sử giá của món `GET /menu-items/{id}/price-history` (BE), khớp hợp đồng FE đã chốt ở Q-02 (PR #165, chưa ✅ từ lúc đó). Q-02 nay đánh dấu ✅ cùng lúc.

## 2026-12-25 — P-07
- **P-07**: sửa món đã duyệt lưu bản đề xuất, khách vẫn thấy bản cũ (BE), PR #256.

## 2026-12-25 — T-01, T-02, T-04 (batch)
- **T-01**: test session hết hạn bị từ chối (BE), PR #264.
- **T-02**: test chặn hồi quy N+1 ở báo cáo tổng hợp toàn chuỗi (BE), PR #263 — phát hiện và sửa luôn N+1 thật ở `chain_revenue`.
- **T-04**: test 2 nhân viên cùng hủy một món, concurrency (BE), PR #265.
- Trang mới: [[kiem-thu-be]] — tổng hợp 3 mẫu test.
