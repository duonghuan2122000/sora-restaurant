---
title: Kiến trúc & công nghệ
date: 2026-12-05
tags: [cong-nghe, kien-truc]
sources: [docs/yeu-cau-phi-chuc-nang.md#1-công-nghệ-sử-dụng, app/be/Cargo.toml, app/be/src, CLAUDE.md]
---

# Kiến trúc & công nghệ

| Thành phần | Công nghệ | Ghi chú |
| --- | --- | --- |
| Backend (API) | [Laravel for Rust](https://laravel.com/rust/docs/installation) **0.1.6** (ghim cứng) | Framework Rust trên Axum + Tokio, beta. Rust 1.99+ (`rust-toolchain.toml`) |
| Cơ sở dữ liệu | MySQL | feature `database-mysql` (mặc định framework là PostgreSQL) |
| Frontend | Vue 3 (`create-vue`) + shadcn-vue | 1 codebase cho trang khách, quản trị, KDS; gọi API riêng |
| Lưu trữ file | Garage (S3-compatible, tự host) | Qua filesystem S3 của Laravel for Rust, feature `s3` — xem [[luu-tru-file]] |
| Thời gian thực | Broadcasting + Laravel Reverb | Giao thức Pusher; client Echo + pusher-js, feature `reverb` — xem [[thoi-gian-thuc]] |

## Kiến trúc: tách UI, gọi API
- Backend **chỉ là API JSON** — không dùng starter Inertia+React mặc định của framework. Route `src/routes/api.rs` (tự có tiền tố `/api`) chỉ giữ `/health` và gọi module từng làn trong `src/routes/api/` (N-07); kênh broadcasting `src/routes/channels.rs` (`POST /broadcasting/auth`). Mọi lỗi API có dạng `{ code, message, errors? }` (N-12, `src/http/error.rs`, `ApiError`, mục 8 `docs/yeu-cau-phi-chuc-nang.md`); thông báo validation mặc định của khung là tiếng Anh nên mỗi `#[validate]` phải đặt `.message(...)` tiếng Việt. FE (N-13): `api()`/`web()` ném `ApiError` đọc đúng dạng này (`status`, `code`, `message`, `errors`; sai quy ước → thông báo tiếng Việt chung, mất mạng → status 0 `network_error`); form dùng `useFormErrors` + `FieldError`.
- Frontend Vue build tĩnh, gọi API qua HTTPS; CORS cấu hình cho domain frontend (xem `app/be/src/config/cors.rs`).
- Ba bề mặt dùng chung một bộ API: khách (không đăng nhập, bàn xác định qua token QR), quản trị, KDS (đăng nhập theo vai trò).

## Phiên bản & ghim cứng
`Cargo.toml` ghim `laravel-rust = "=0.1.6"`, features `["database-mysql", "s3", "reverb"]`. Nâng phiên bản chỉ khi đã đọc changelog và chạy lại toàn bộ test — framework còn beta, API/cấu hình có thể đổi.

**Tài liệu đúng phiên bản nằm trong crate** (không tin kiến thức sẵn có về framework vì còn mới): `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/` (cần `cargo fetch` nếu chưa có). Trang web: https://laravel.com/rust/docs

**Bug đã biết (0.1.6, phát hiện ở E-13)**: `db::table().upsert()` của query builder đôi khi sinh INSERT thuần (thiếu `ON DUPLICATE KEY UPDATE`) dưới tải đồng thời thật — tái lập được bằng test 2 request `tokio::join!` ghi cùng khóa. Workaround: dùng raw SQL qua `db::query!("INSERT ... ON DUPLICATE KEY UPDATE ...")` cho mọi upsert cần đúng dưới concurrency, không dùng `db::table().upsert()`, cho tới khi framework fix (theo dõi changelog khi nâng phiên bản). Xem áp dụng thực tế: [[menu-va-da-chi-nhanh]] (sửa giá riêng chi nhánh).

## Lệnh vận hành

**Backend** (`app/be`):
```sh
cp .env.example .env && cargo run -- key:generate
cargo run                 # server http://127.0.0.1:8000
cargo run -- migrate
cargo run -- route:list
cargo test
cargo fmt --check && cargo clippy --all-targets
```
`REVERB_APP_SECRET` phải có giá trị, nếu trống app không khởi động (kể cả `key:generate`). Migration đặt thẳng trong `database/migrations/` (không thư mục con); `build.rs` theo dõi thư mục này.

**Frontend** (`app/fe`):
```sh
cp .env.example .env
npm install
npm run dev
npm run build        # gồm type-check
npm run test:unit
npm run lint
```
Vue 3 + TypeScript + vue-router + Pinia + Vitest; Tailwind CSS v4; **shadcn-vue** (`components.json`: style new-york, màu neutral, icon lucide). Component UI ở `src/components/ui/`. Gọi backend qua `src/lib/api.ts` (`VITE_API_URL`); WebSocket qua `src/lib/echo.ts`. `src/lib/*.ts` còn chứa type + helper theo domain dùng chung FE (vd. `menuItems.ts`, và từ F-04 `customerMenu.ts` — type `MenuItem`/`MenuCategory`/`CustomerMenu` phản chiếu hợp đồng JSON `GET /api/customer/sessions/{token}/menu` (E-11) + dữ liệu giả `fakeCustomerMenu` tĩnh trong code, dùng để dựng UI menu khách F-05…F-12 trước khi nối API thật; không thêm trường ngoài hợp đồng E-11).

Nếu `npm install` (npm 10) lỗi `Cannot read properties of null (reading 'edgesOut')`, dùng `npx npm@11 install`. Thêm component shadcn-vue: `npx shadcn-vue@latest add <tên>`.

## Giao diện & khả dụng
- Mobile-first: ~390 px (điện thoại), ~820 px (iPad), ≥ 1280 px (laptop).
- Trang khách: chữ ≥ 14 px, vùng bấm ≥ 44 px, tiếng Việt mặc định.
- Hỗ trợ sáng/tối.
- Tham khảo `prototype/index.html` — xem [[prototype-ui]].

## Hiệu năng
- Trang menu khách tải < 2 giây trên 4G.
- Ảnh món nén WebP ≤ 300 KB, cắt vuông, lazy-load; CDN/reverse proxy cache trước Garage.
- Menu khách cache theo chi nhánh; xóa cache khi menu chung/ghi đè thay đổi.

## Bảo mật
- HTTPS toàn bộ.
- Token QR ngẫu nhiên ≥ 12 ký tự; đổi QR = thu hồi token cũ ngay.
- Rate limit theo IP và theo bàn cho gửi đơn/gọi nhân viên.
- Phân quyền kiểm ở **server** theo vai trò + chi nhánh được giao.
- Mật khẩu băm bcrypt, cost 12 (mặc định của framework, `BCRYPT_ROUNDS`). Lộ trình ghi "argon2/bcrypt"; chọn bcrypt vì framework có sẵn và đạt yêu cầu băm an toàn (A-01). Chi tiết đăng nhập: [[dang-nhap-va-phien]].
- Nhật ký: sửa giá, hủy món, đóng bàn, duyệt món.
- Bucket Garage không mở công khai ghi; chỉ backend có khóa ghi.

## Dữ liệu & vận hành
- Sao lưu MySQL hằng ngày; sao lưu bucket Garage định kỳ.
- Giữ dữ liệu đơn tối thiểu 2 năm.
- Tiền lưu số nguyên VNĐ.

## Điểm cần chốt khi dựng khung (còn lại sau N-03: spike N-04, N-05)
- ~~Tự host Reverb ổn định~~ — **đã chốt (N-03)**: `reverb:start` là tiến trình riêng, production đặt sau reverse proxy TLS hoặc dùng Reverb trên Laravel Cloud. Chi tiết: [[thoi-gian-thuc]].
- Client Vue dùng `laravel-echo` + `pusher-js` trực tiếp (tài liệu mẫu dùng `@laravel/echo-react`).
- ~~Xác thực cho frontend tách riêng~~ — **đã chốt (N-01)**: cookie session nhóm `web` + CSRF, FE và API cùng site. `/api/*` không có session nên API cần đăng nhập nằm trong nhóm `web`; `/broadcasting/auth` cũng ở nhóm `web` nên N-05 dùng chung. FE: `credentials: 'include'` + header `X-XSRF-TOKEN`. Chi tiết: `docs/yeu-cau-phi-chuc-nang.md` mục 1.5, bằng chứng `.specify/specs/N-01/evidence/`.
- ~~Driver queue cho broadcasting~~ — **đã chốt (N-03)**: driver `database` (bảng `jobs` trong MySQL), dev chạy `queue:work --sleep=1`. Redis chỉ cân nhắc khi lưu lượng vượt bảng `jobs`.
- Garage không có ví dụ chính thức trong tài liệu filesystem, nhưng đã chạy thử đạt (N-02): xem [[luu-tru-file]].

## Liên quan
[[thoi-gian-thuc]] · [[luu-tru-file]] · [[trang-thai-code]] · [[lo-trinh-trien-khai]] (Đợt 0 — spike N-04, N-05 còn lại)
