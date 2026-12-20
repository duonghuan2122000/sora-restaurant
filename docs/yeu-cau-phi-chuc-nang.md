# Yêu cầu phi chức năng — Sora Restaurant

Cập nhật: 05/12/2026 · Laravel for Rust 0.1.6 · Đi kèm [tài liệu nghiệp vụ](nghiep-vu.md)

## 1. Công nghệ sử dụng

| Thành phần | Công nghệ | Ghi chú |
| --- | --- | --- |
| Backend (API) | [Laravel for Rust](https://laravel.com/rust/docs/installation) **0.1.6** | Framework Rust dựng trên Axum + Tokio. Bản beta mới nhất trên crates.io (phát hành 03/12/2026). Yêu cầu Rust 1.99 trở lên. |
| Cơ sở dữ liệu | MySQL | Feature `database-mysql` (mặc định của framework là PostgreSQL). |
| Frontend | Vue 3 tạo bằng `create-vue` + shadcn-vue | Ứng dụng tách riêng, gọi API của backend. Một codebase cho trang khách (menu QR), quản trị và màn hình bếp (KDS). |
| Lưu trữ file | Garage (S3-compatible, tự host) | Qua [filesystem S3](https://laravel.com/rust/docs/filesystem) của Laravel for Rust, feature `s3`. |
| Thời gian thực | [Broadcasting](https://laravel.com/rust/docs/broadcasting) qua Laravel Reverb | Giao thức Pusher; client dùng Laravel Echo + pusher-js. Feature `reverb`. |

### 1.1 Phiên bản backend

Ghim đúng phiên bản vì framework còn beta (trước 1.0 có thể đổi API và cấu hình), và commit `Cargo.lock`:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.6", features = ["database-mysql", "s3", "reverb"] }
```

Nâng phiên bản chỉ khi đã đọc thay đổi và chạy lại toàn bộ test.

### 1.2 Kiến trúc: tách UI, gọi API

- Backend chỉ cung cấp API JSON (không dùng starter Inertia + React mặc định của framework) và endpoint xác thực kênh `POST /broadcasting/auth`.
- Frontend Vue build tĩnh, gọi API qua HTTPS; cấu hình CORS cho tên miền frontend.
- Ba bề mặt dùng chung một bộ API: khách (không đăng nhập, xác định bàn bằng token QR), quản trị và KDS (đăng nhập theo vai trò).

### 1.3 Lưu file trên Garage

Cấu hình theo trang filesystem của Laravel for Rust; Garage dùng như một endpoint S3-compatible (cùng cách với MinIO mà tài liệu nêu):

```dotenv
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=<key Garage>
AWS_SECRET_ACCESS_KEY=<secret Garage>
AWS_DEFAULT_REGION=garage          # khớp s3_region trong cấu hình Garage
AWS_BUCKET=sora-media
AWS_ENDPOINT=https://s3.sora.internal # BE kết nối kho (địa chỉ nội bộ)
AWS_PUBLIC_ENDPOINT=https://s3.sora.vn # địa chỉ S3 API trình duyệt truy cập được, dùng ký URL tải lên
AWS_USE_PATH_STYLE_ENDPOINT=true
AWS_URL=https://media.sora.vn      # domain công khai/CDN phục vụ ảnh
```

- Ảnh món, logo, ảnh bìa: bucket cho phép đọc công khai; đĩa `s3_public` (`src/config/filesystems.rs`) cùng bucket với `s3` nhưng ký URL tải lên bằng `AWS_PUBLIC_ENDPOINT` (fallback `AWS_ENDPOINT` nếu trống) và tạo URL hiển thị bằng `AWS_URL` (`storage::disk("s3_public")?.url(...)`). Chữ ký SigV4 gắn với host nên URL tải lên trả cho trình duyệt phải ký bằng địa chỉ trình duyệt truy cập được; các thao tác đọc/ghi/xóa của BE vẫn dùng đĩa `s3` với `AWS_ENDPOINT` nội bộ. Framework không tự đổi ACL; quyền đọc do chính sách bucket trên Garage quyết định.
- Trình duyệt tải ảnh thẳng lên bucket `sora-media` (`PUT` cross-origin từ origin FE) nên bucket cần CORS: `docker/garage/init.sh` đặt bằng `aws s3api put-bucket-cors` cho `AllowedOrigins = FRONTEND_URL`, method `PUT, GET, HEAD`, header `*`.
- File nội bộ (xuất báo cáo, PDF in QR): bucket riêng tư, phát URL tạm bằng `storage::temporary_url(..., 5.minutes())`.
  - **R-08**: đĩa `private` (`src/config/filesystems.rs`) trỏ bucket `AWS_PRIVATE_BUCKET` (`sora-private`), dùng chung endpoint/khóa `AWS_*`; `GET /branches/{branch}/reports/revenue/export` ghi CSV `exports/revenue/<branch>/<uuid>.csv` và trả `{url, filename, expires_in: 300}`.
- Tải ảnh từ trình duyệt: dùng `storage::temporary_upload_url` trên đĩa `s3_public` để trình duyệt tải thẳng lên Garage; backend kiểm tra loại file và kích thước, rồi nén về WebP ≤ 300 KB.
- **API tải ảnh (N-21)**, nhóm `web` (cần session; không có tiền tố `/api`), code `app/be/src/http/handlers/uploads.rs`, test `tests/uploads.rs`:
  - `POST /uploads/presign` `{purpose: logo|cover|item, content_type: image/jpeg|png|webp, size: 1..5242880}` → `{key: "uploads/<purpose>/<uuid>.<jpg|png|webp>", upload: {url, method, headers}, expires_in: 300, max_size}` — `upload.url` ký bằng `AWS_PUBLIC_ENDPOINT`; sai loại/cỡ/mục đích → 422 `validation_failed` kèm `errors.<trường>`.
  - `POST /uploads/confirm` `{key}` → kiểm key đúng mẫu do server sinh (sai → 422), file tồn tại (không → 404), dung lượng thực ≤ 5 MB và byte đầu đúng JPEG/PNG/WebP khớp đuôi; sai thì **xóa file** và trả 422; đúng → `{path, url, content_type, size}` (idempotent; `url` dựng từ `AWS_URL`). Chưa đăng nhập → 401. **Nén (N-22)**: sau khi qua kiểm tra, ảnh được cắt vuông phần giữa, thu nhỏ về ≤ 1200 px, nén WebP lossy ≤ 300 KB (`src/services/images.rs`, crate `image` + `webp`); lưu thành `uploads/<purpose>/<uuid>.webp`, xóa ảnh gốc nếu khác đuôi, `path/url/content_type/size` trả về là của ảnh đã nén; WebP vuông ≤ 300 KB giữ nguyên; ảnh hỏng không giải mã được → xóa file, 422. **Chỉ Owner + Manager** (A-04, `require_roles(MANAGEMENT)`): Staff/Kitchen → 403 `forbidden`.

**Đã kiểm chứng với Garage 2.6.0 (spike N-02, bằng chứng ở `.specify/specs/N-02/evidence/`, test `app/be/tests/garage_spike.rs`):**

- Dùng hai bucket: `sora-media` (công khai) và `sora-private`; một key có quyền đọc/ghi cả hai (`garage bucket allow --read --write --owner <bucket> --key <key>`).
- **Đọc công khai**: S3 API của Garage không có ACL/policy công khai kiểu AWS. Bật `garage bucket website --allow sora-media`; ảnh được phục vụ qua **web endpoint** của Garage (`[s3_web]`, mặc định cổng 3902, chọn bucket theo Host `<bucket>.<root_domain>`). Vì vậy `AWS_URL` phải trỏ tới tên miền công khai chuyển tiếp (reverse proxy/CDN) về web endpoint với Host đúng tên bucket, ví dụ `AWS_URL=http://sora-media.web.garage.localhost:3902` khi thử cục bộ. `disk.url(path)` ghép `AWS_URL` + đường dẫn, không ký.
- **URL tải lên tạm**: `temporary_upload_url(path, 5.minutes())` trả URL presigned SigV4 + method `PUT` + headers; client phải gửi nguyên method/headers. Garage nhận bình thường (cần `AWS_DEFAULT_REGION=garage` khớp `s3_region`, và path-style).
- **URL tạm 5 phút** cho bucket riêng: `temporary_url(path, 5.minutes())` đọc được; bỏ chữ ký thì bị từ chối; URL quá hạn bị từ chối. `X-Amz-Expires` có thể là 299 hoặc 300 giây.
- Cấu hình Garage tối thiểu: `s3_region = "garage"`, `[s3_api]` cổng 3900 (đây là `AWS_ENDPOINT`), `[s3_web]` cổng 3902, `replication_factor = 1` cho môi trường thử.
- Chạy lại test: `GARAGE_PUBLIC_BUCKET=… GARAGE_PRIVATE_BUCKET=… GARAGE_PUBLIC_URL=… cargo test --test garage_spike -- --ignored` (cần Garage đang chạy và `AWS_*` đã đặt).

### 1.4 Thời gian thực bằng Broadcasting + Reverb

- Backend phát sự kiện qua queue tới Reverb; Reverb giữ kết nối WebSocket với trình duyệt. Cần chạy cả queue worker và Reverb (`laravel reverb:start`).
- Sự kiện cần đẩy ngay (đơn mới, gọi nhân viên) dùng tùy chọn `immediately` để không phải chờ queue.
- Kênh dự kiến:

| Kênh | Loại | Ai nghe | Sự kiện |
| --- | --- | --- | --- |
| `branch.{id}.service` | private | Phục vụ, Quản lý của chi nhánh | Lượt gọi mới, gọi nhân viên, món sẵn sàng |
| `branch.{id}.kitchen` | private | Bếp / Bar của chi nhánh | Lượt gọi đã xác nhận, hủy món |
| `branch.{id}.menu` | public | Khách đang xem menu chi nhánh | Món hết, đổi giá |
| `session.{token}` | public, tên kênh chứa token phiên ngẫu nhiên | Khách tại bàn | Trạng thái món, đóng bàn |
| `user.{id}` | private | Từng người dùng | Thông báo cá nhân (duyệt món, giá chung thay đổi) |

- Kênh private được ủy quyền trong `src/routes/channels.rs` theo vai trò và chi nhánh được giao; kênh không đăng ký thì không ai nghe được.
- Frontend: `laravel-echo` + `pusher-js` với `broadcaster: 'reverb'`; theo dõi trạng thái kết nối để tự nối lại và đồng bộ.
- Sự kiện nghiệp vụ đầu tiên (**RT-04**): `order.batch.created` trên kênh private `branch.{id}.service`, phát ngay (không qua queue) khi tạo mới lượt gọi ở trạng thái chờ xác nhận (không phát khi gửi lại trùng khóa hoặc chi nhánh bật tự động xác nhận); payload `{batch_id, session_id, table_name, source}`. Màn "Đơn chờ xác nhận" nghe `'.order.batch.created'` rồi tải lại `GET /branches/{id}/order-batches/pending`.
- **RT-08**: `MenuChanged` `{branch_id}` trên kênh public `branch.{id}.menu`, phát ngay sau khi xóa cache menu (đổi món/giá/hết món/ghi đè; đổi menu chung → mọi chi nhánh đang hoạt động; tự mở bán lại 00:00). Client tải lại menu qua API, sự kiện không mang dữ liệu món.
- Biến môi trường: `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET` (chỉ ở server), `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME`; frontend chỉ nhận app key, host, port, scheme.

### 1.5 Xác thực cho frontend tách riêng (đã chốt ở N-01)

**Quyết định: cookie session (nhóm route `web`) + CSRF, frontend và API cùng site.** Bằng chứng: `.specify/specs/N-01/evidence/`.

- Lý do: `POST /broadcasting/auth` do `routing.channels` đăng ký **trong nhóm `web`** (session + CSRF) nên N-05 dùng chung cơ chế, không cần nối thêm; không để token trong JS (tránh XSS đánh cắp); đăng xuất và đổi mật khẩu thu hồi ngay; ít code tùy biến nhất.
- Phương án token (`RequestGuard` + `Authenticate::via`, bearer) hoạt động được trên nhóm `api` (stateless) nhưng phải tự lưu/xoay/thu hồi token và tự đăng ký `Channels` cho `/broadcasting/auth`. Chỉ cân nhắc nếu sau này có app di động riêng.
- Route nhóm `api` (`/api/*`) **không có session**. Mọi API cần đăng nhập phải nằm trong nhóm `web` (không có tiền tố `/api`; spike dùng `/auth/csrf`, `/auth/login`, `/auth/me`, `/auth/logout`) hoặc thêm middleware session vào nhóm `api` — hạng mục A-01 chọn khi dựng API thật.
- Luồng: FE gọi `GET /auth/csrf` (nhận cookie `XSRF-TOKEN` đọc được từ JS và cookie session `HttpOnly`), rồi gửi `fetch(..., { credentials: 'include' })` kèm header `X-XSRF-TOKEN` = giá trị cookie `XSRF-TOKEN` (giải mã URL). Thiếu CSRF → 419; sai mật khẩu → 422; chưa đăng nhập → 401. Mã: `app/fe/src/lib/api.ts` (`web()`), `app/fe/src/stores/auth.ts`.
- Cấu hình BE: `FRONTEND_URL` (CORS `origins`, `credentials: true`, paths gồm `auth/*` và `broadcasting/auth` trong `src/config/cors.rs`); `auth.session::<model::Users<User>>()` trong `src/app.rs`; `SESSION_DRIVER=database` khi chạy thật (bảng `sessions`), cookie `SameSite=Lax`, `Secure` tự bật khi `APP_URL` là https.
- Điều kiện triển khai: FE và API phải **cùng site** (ví dụ `app.example.com` và `api.example.com`) vì cookie `SameSite=Lax`; khi khác subdomain đặt `SESSION_DOMAIN=.example.com` để cookie `XSRF-TOKEN` đọc được từ FE. Dev: `localhost:5173` ↔ `localhost:8000` (cùng site, khác cổng) chạy được trong Chrome.
- Ủy quyền kênh private (**đã kiểm chứng ở N-05**, bằng chứng `.specify/specs/N-05/evidence/`): callback kênh trong `src/routes/channels.rs` nhận `Authenticated<User>` — khách bị `403` tự động, kênh chưa đăng ký bị `403`, callback trả `false` bị `403`; đã đăng nhập + callback `true` → `200` kèm chữ ký. Thiếu `X-XSRF-TOKEN` → `419`. Client: pusher-js mặc định dùng XHR không gửi cookie chéo cổng và không có header CSRF, nên `createEcho()` truyền `channelAuthorization.customHandler` (`channelAuthorizer` trong `app/fe/src/lib/echo.ts`) gọi `fetch(<API>/broadcasting/auth, { credentials: 'include', header X-XSRF-TOKEN đọc lúc gọi })`. Trang thử `/spike/echo-private`; kênh thử `private-spike.private` (cho phép), `private-spike.denied` (luôn từ chối), route phát `POST /api/realtime/spike/private` — gỡ trước production.
- Lưu ý test BE: kết nối broadcast `discard` mặc định của test luôn trả 403 cho `/broadcasting/auth` (không ký được); test ủy quyền dùng `#[laravel::test(app = app_with_reverb)]` đặt `BROADCAST_CONNECTION=reverb` + khóa giả (xem `app/be/tests/broadcast_auth.rs`). Test client luôn gắn same-origin nên không kiểm được CSRF 419 trong `cargo test`; đã kiểm bằng HTTP thật (`evidence/csrf-check.log` (đã dọn)).
- **Kiểm vai trò theo nhóm route (A-04)**: middleware `require_roles(<nhóm>)` trong `app/be/src/http/middleware/roles.rs`, khai báo ngay ở route: `route.middleware(require_roles(SERVICE)).group(|route| { ... })`. Chưa đăng nhập (hoặc tài khoản bị khóa giữa phiên) → 401 `unauthenticated`; vai trò không thuộc nhóm (kể cả giá trị lạ) → 403 `forbidden` "Bạn không có quyền thực hiện thao tác này.". Nhóm dùng chung theo `docs/nghiep-vu.md` mục 2: `OWNER` (chỉ Owner), `MANAGEMENT` (Owner + Manager), `SERVICE` (Owner + Manager + Staff), `KITCHEN` (Owner + Manager + Kitchen), `STAFF_ANY` (cả 4). Nhóm lồng nhau phải thỏa mọi lớp. Chỉ kiểm vai trò; kiểm chi nhánh được giao làm ở A-05. Test: `app/be/tests/roles.rs`.
- **Kiểm chi nhánh được giao (A-05)**: `app/be/src/http/middleware/branches.rs`. Route có tham số `{branch}` (id chi nhánh) khai báo thêm sau kiểm vai trò: `route.middleware(require_roles(SERVICE)).middleware(require_branch).group(|route| { ... })`. Owner có quyền mọi chi nhánh (không cần dòng `user_branches`), chi nhánh không tồn tại → 404 `not_found`; Manager/Staff/Kitchen chỉ chi nhánh có dòng `user_branches`, không được giao (kể cả chi nhánh không tồn tại, để không lộ thông tin) → 403 `forbidden` "Bạn không được giao chi nhánh này."; id không phải số → 404. Kiểm mỗi yêu cầu (gỡ giao giữa phiên có hiệu lực ngay). Không có `{branch}` trên đường dẫn thì gọi `branch_access(&user, branch_id)`; lọc danh sách nhiều chi nhánh dùng `branch_scope(&user)` → `BranchScope::All | Only(ids)`. Điểm truy cập `GET /auth/branches/{branch}` (nhóm `web`, `STAFF_ANY`) trả `{id, code, name, station}` của chi nhánh làm việc. Test: `app/be/tests/branches_access.rs`.
- **API nhân viên (A-07)**: `app/be/src/http/handlers/users.rs`, nhóm `web` với `require_roles(MANAGEMENT)`. `GET /users` (lọc `role`, `branch`, `active`, `q`; phân trang `page`/`per_page` ≤ 100; trả `{data, page, per_page, total}`), `POST /users` (201), `PATCH /users/{user}` (sửa một phần `name`, `email`, `phone`, `role`, `branches`). Owner thấy/thao tác mọi người trừ tài khoản owner; Manager chỉ người có chi nhánh chung với mình, chỉ tạo staff/kitchen, chỉ giao chi nhánh trong phạm vi và không đổi vai trò (403 nếu vi phạm; không tồn tại → Owner 404, Manager 403). Email lưu chữ thường, phone bỏ khoảng trắng, duy nhất (422 theo trường). Không đổi `active`/mật khẩu (A-09). **Trạm bếp (A-08)**: trường `stations` = mảng `{branch_id, station}` với `station` ∈ `kitchen|bar|counter`; chỉ vai trò `kitchen` có trạm (vai trò khác kèm trạm → 422 `stations`); Kitchen thuộc đúng một chi nhánh và phải có trạm khi tạo, khi đổi vai trò sang kitchen, khi đổi chi nhánh hoặc khi gửi `stations` (thiếu → 422); trạm ngoài phạm vi Manager → 403; không gửi `stations` thì giữ nguyên trạm; đổi từ kitchen sang vai trò khác xóa trạm; Manager tạo vai trò manager/owner → 403. Nhật ký có `stations`. Ghi nhật ký `user.create`/`user.update`. Test: `app/be/tests/staff_accounts.rs`.
- **API khóa/mở tài khoản, đặt lại mật khẩu (A-09)**: cùng `users.rs`, nhóm `web` với `require_roles(MANAGEMENT)`. `POST /users/{user}/deactivate`, `POST /users/{user}/activate` (idempotent, trả thông tin nhân viên), `POST /users/{user}/password` (`{password}` ≥ 8 ký tự, 422 nếu sai). Owner thao tác mọi nhân viên (id không có → 404); Manager chỉ staff/kitchen có chi nhánh chung (ngoài phạm vi, manager khác, không tồn tại → 403). Không ai khóa/đặt mật khẩu tài khoản owner hoặc tự khóa mình (403). Khóa đặt `users.active = false`: không đăng nhập được và phiên đang mở bị đăng xuất ở yêu cầu kế tiếp (`Accounts::find` lọc `active`); đặt lại mật khẩu băm mật khẩu mới và xóa `remember_token`, không đổi `active`. Ghi nhật ký `user.deactivate`/`user.activate`/`user.reset_password` (before/after chỉ có `active`, không có mật khẩu). Test: `app/be/tests/staff_status.rs`.
- Rủi ro còn lại: framework beta; cần giữ `Accept: application/json` để nhận 401 thay vì chuyển hướng; chưa kiểm thử hết hạn phiên; giới hạn tần suất đăng nhập đã làm ở A-02.

## 2. Hiệu năng

- Trang menu khách tải xong dưới 2 giây trên mạng 4G.
- Ảnh món nén WebP ≤ 300 KB, cắt vuông, lazy-load; phục vụ qua CDN hoặc reverse proxy có cache trước Garage.
- Menu khách được cache theo chi nhánh; xóa cache khi menu chung hoặc phần ghi đè của chi nhánh thay đổi.

## 3. Thời gian thực

- Trễ dưới 2 giây từ lúc khách gửi đơn tới lúc nhân viên thấy; tương tự cho trạng thái món và thông báo.
- Kênh theo chi nhánh (đơn, KDS, sơ đồ bàn) và theo phiên bàn (trang khách); mất kết nối thì tự kết nối lại và đồng bộ.

## 4. Giao diện & khả dụng

- Phong cách shadcn, mobile-first; đáp ứng điện thoại (~390 px), iPad (~820 px) và laptop/PC (≥ 1280 px).
- Trang khách: chữ ≥ 14 px, vùng bấm ≥ 44 px, tiếng Việt mặc định; tiếng Anh (tên món nhập 2 ngôn ngữ) ở giai đoạn 2.
- Hỗ trợ giao diện sáng và tối.

## 5. Bảo mật

- HTTPS toàn bộ.
- Token QR ngẫu nhiên ≥ 12 ký tự, không đoán được; đổi QR là thu hồi token cũ ngay.
- Rate limit theo IP và theo bàn cho gửi đơn và gọi nhân viên.
- Phân quyền kiểm tra ở server theo vai trò và chi nhánh được giao; nhân viên không truy cập được dữ liệu chi nhánh khác.
- Mật khẩu băm bằng bcrypt hoặc argon2.
- Giới hạn đăng nhập sai (A-02): mỗi cặp tên đăng nhập (đã chuẩn hóa) + IP được sai 5 lần, mỗi IP 20 lần; lượt được trả lại dần trong 15 phút (cặp 1 lượt / 3 phút, IP 1 lượt / 45 giây). Hết lượt → 429 `too_many_requests` kèm `Retry-After`, kể cả khi mật khẩu đúng; đăng nhập thành công xóa bộ đếm của cặp. Ngưỡng trên là chính sách hiện hành, chủ dự án đã xác nhận giữ nguyên (A-13). Bộ đếm nằm trong cache store `database` (bảng `cache`, migration `create_cache_table`; `CACHE_STORE=database` trong `.env.example` và test) nên không mất khi khởi động lại và dùng chung giữa nhiều tiến trình; có thể đổi sang `redis`, không dùng `memory` khi chạy thật.
- Nhật ký thao tác sửa giá, hủy món, đóng bàn, duyệt món.
- Bucket Garage không mở công khai ghi; chỉ backend có khóa ghi, ảnh công khai đọc qua đường dẫn chỉ-đọc hoặc URL ký.

## 6. Dữ liệu & vận hành

- Sao lưu MySQL hằng ngày; sao lưu bucket Garage định kỳ.
- Giữ dữ liệu đơn tối thiểu 2 năm.
- Tiền lưu bằng số nguyên VNĐ, không dùng số thực.

## 7. Điểm cần chốt khi dựng khung

- ~~Tài liệu broadcasting khuyến nghị Reverb được quản lý trên Laravel Cloud~~ — **đã chốt ở N-03** (kết quả thử, bằng chứng `.specify/specs/N-03/evidence/`): dev chạy `reverb:start` local; production có thể tự host Reverb như một tiến trình riêng (`laravel reverb:start`, biến `REVERB_SERVER_HOST`/`REVERB_SERVER_PORT`), đặt sau reverse proxy có TLS (`REVERB_SERVER_PATH` nếu proxy gắn tiền tố), hoặc dùng Reverb trên Laravel Cloud nếu muốn không tự vận hành. Chưa kiểm chứng: cấu hình reverse proxy/TLS thực tế và giám sát tiến trình (làm khi dựng production).
- ~~Ví dụ client trong tài liệu dùng `@laravel/echo-react`; với Vue dùng gì~~ — **đã chốt ở N-04** (kết quả thử, bằng chứng `.specify/specs/N-04/evidence/`): dùng `laravel-echo` + `pusher-js` trực tiếp qua `createEcho()` (`app/fe/src/lib/echo.ts`), cấu hình bằng các biến `VITE_REVERB_APP_KEY`, `VITE_REVERB_HOST`, `VITE_REVERB_PORT`, `VITE_REVERB_SCHEME`, `VITE_API_URL` (xem `app/fe/.env.example`). **Lưu ý quan trọng khi `.listen()`**: backend laravel-rust phát tên event trần (ví dụ `BroadcastSpikeQueued`, không có namespace `App\Events\`), nhưng Echo mặc định tự thêm tiền tố namespace kiểu Laravel PHP khi tên event không bắt đầu bằng dấu `.` — phải gọi `.listen('.BroadcastSpikeQueued', ...)` (có dấu `.` ở đầu) thì mới nhận được sự kiện; thiếu dấu `.` sẽ không nhận được gì mà không báo lỗi rõ. Trang spike kiểm chứng: `app/fe/src/views/EchoSpikeView.vue` (route `/spike/echo`), nhận sự kiện từ kênh công khai `spike.reverb` của N-03 trong dưới 2 giây; dọn kết nối (`leaveChannel`/`disconnect`) khi rời trang; phân biệt rõ trạng thái đang kết nối/đã kết nối/lỗi qua `connection.bind('connected'|'unavailable'|'failed'|'error', ...)`.
- ~~Cách ủy quyền kênh private với cookie session~~ — **đã chốt ở N-05**: xem mục 1.5 (`customHandler` bằng `fetch` + CSRF; callback `Authenticated<User>`). Kết quả thật: đăng nhập nhận sự kiện trong ~23 ms, khách bị 403 và không nhận gì.
- ~~Xác thực cho frontend tách riêng~~ — **đã chốt ở N-01**: cookie session, xem mục 1.5.
- ~~Driver queue cho broadcasting (bảng queue trong MySQL hay Redis)~~ — **đã chốt ở N-03**: driver `database` (bảng `jobs` trong MySQL, migration `2026_12_05_000002_create_jobs_table.rs`). Lý do: đã có MySQL, không thêm dịch vụ vận hành; kết quả thử: sự kiện qua queue tới client trong ~0.29 s với worker `--sleep=1`, không mất khi worker tắt (job chờ trong `jobs` rồi được gửi khi bật lại). Sự kiện cần đẩy ngay (`immediately`) tới client trong ~3 ms, không phụ thuộc worker. Redis chỉ cân nhắc nếu lưu lượng vượt khả năng của bảng `jobs`.
- **Cách chạy thử N-03 (dev)**, theo thứ tự: MySQL → `cargo run -- migrate` → `cargo run -- queue:work --sleep=1` → `cargo run -- reverb:start` → API `cargo run`. `--sleep=1` là bắt buộc để đạt dưới 2 giây; mặc định là 3 giây. Route thử tạm: `POST /api/realtime/spike/queued` và `/immediate` (phát lên kênh `spike.reverb`); **gỡ trước khi lên production**.
- ~~Garage chưa được tài liệu filesystem nêu~~ — đã chạy thử (N-02, Garage 2.6.0): tải lên tạm, URL công khai, URL tạm 5 phút đều chạy; xem mục 1.3.

## 8. Quy ước lỗi API (N-12)

Mọi lỗi của API (route `/api/*` hoặc client gửi `Accept: application/json`) có cùng dạng, do `app/be/src/http/error.rs` chuẩn hóa qua `with_errors`:

```json
{
  "code": "validation_failed",
  "message": "Dữ liệu không hợp lệ.",
  "errors": { "email": ["Email không đúng định dạng."] }
}
```

- `code`: chuỗi chữ thường gạch dưới, **ổn định** — FE phân nhánh theo `code`, không theo `message`.
- `message`: tiếng Việt, hiển thị được cho người dùng. Lỗi 5xx luôn là thông báo chung, không lộ chi tiết nội bộ (kể cả khi `APP_DEBUG=true` ở phản hồi API).
- `errors`: chỉ có khi `validation_failed`; khóa là tên trường (lồng nhau dùng dấu chấm), giá trị là mảng thông báo.

| code | HTTP | Khi nào |
|---|---|---|
| `validation_failed` | 422 | Dữ liệu gửi lên sai (có `errors`) |
| `unauthenticated` | 401 | Chưa đăng nhập |
| `forbidden` | 403 | Không đủ quyền |
| `not_found` | 404 | Không có tài nguyên / đường dẫn |
| `method_not_allowed` | 405 | Sai phương thức |
| `conflict` | 409 | Xung đột trạng thái |
| `too_many_requests` | 429 | Giới hạn tần suất |
| `server_error` | 5xx | Lỗi hệ thống |

**Thêm lỗi nghiệp vụ** (mỗi làn tự đặt mã riêng, ví dụ `table_closed`):

```rust
use crate::http::error::ApiError;

return Err(ApiError::abort(409, "table_closed", "Bàn đã đóng."));
// hoặc ApiError::conflict / forbidden / not_found(message) cho mã chung
```

**Lỗi theo trường**: dùng `Valid<T>` hoặc `invalid!(field => "...")` của khung; **mỗi `#[validate(...)]` phải đặt `.message("...")` tiếng Việt** (và `label`) vì thông báo mặc định của khung là tiếng Anh và lớp chuẩn hóa không dịch.

Phản hồi 429 do giới hạn tần suất (`TooManyAttempts`) có thông báo kèm số giây phải chờ và giữ nguyên header `Retry-After` / `X-RateLimit-*` của phản hồi gốc (A-02).
