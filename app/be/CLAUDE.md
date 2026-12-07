@AGENTS.md

# Backend — `app/be`

Xem `CLAUDE.md` ở gốc repo cho tổng quan dự án, nghiệp vụ và quyết định đã chốt; `wiki/index.md` cho tri thức sâu hơn.

- **Laravel for Rust `=0.1.6`** (beta, ghim cứng trong `Cargo.toml`), features `database-mysql`, `s3`, `reverb`. Rust 1.99 (`rust-toolchain.toml`).
- **Chỉ là API JSON**, không dùng Inertia/React. Route trong `src/routes/api.rs` (tự có tiền tố `/api`) chỉ giữ `/health` và gọi `routes()` của từng làn trong `src/routes/api/` (`accounts` A, `brand` B, `menu` C, `tables` D, `overrides` E, `customer` F, `orders` H, `service` S, `kds` K, `calls` G, `realtime` RT, `reports` R, `pricing` Q, `approvals` P) — thêm route của làn nào thì chỉ sửa module đó; kênh broadcasting trong `src/routes/channels.rs` (`POST /broadcasting/auth`).
- **Framework còn mới, kiến thức có sẵn về nó có thể sai.** Tài liệu đúng phiên bản nằm trong crate — đọc ở đó trước khi viết code:
  `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/` (chạy `cargo fetch` nếu chưa có). Trang web: https://laravel.com/rust/docs
- Lệnh (không có Laravel CLI thì dùng `cargo run -- <lệnh>`):

```sh
cd app/be
cp .env.example .env && cargo run -- key:generate
cargo run                 # server http://127.0.0.1:8000
cargo run -- migrate
cargo run -- route:list
cargo test
cargo fmt --check && cargo clippy --all-targets
```

- Seeder mẫu (N-11) ở `database/seeders/` (mỗi làn một file, `database` chỉ gọi lần lượt): `cargo run -- migrate:fresh --seed` dựng 1 thương hiệu, 2 chi nhánh (`sora-q1`, `sora-q3`), 4 tài khoản `owner|manager|staff|kitchen@sora.test` (mật khẩu mẫu `password`, CHỈ dev/test); chạy lại `db:seed` không tạo trùng.
- Migration đặt thẳng trong `database/migrations/` (không thư mục con), schema dump (squash) trong `database/schema/`; cả hai được nhúng vào binary lúc build (`.with_migrations`/`.with_schema` trong `src/app.rs`) và `build.rs` theo dõi hai thư mục này để Cargo build lại khi có file mới.
- `REVERB_APP_SECRET` phải có giá trị, nếu trống thì app không khởi động (kể cả `key:generate`).
- Test chạy trên MySQL với `.refresh_database()` (đã bật trong `src/testing.rs`): mỗi test một bản sao DB riêng (`<tên>_1`, `<tên>_2`…), rollback khi xong. Cấu hình:
  1. MySQL 8 (khớp service `mysql:8` dùng ở CI) + DB `sora_restaurant_test` + user `sora`@`%` (không mật khẩu, quyền tạo database) **đã cài sẵn trong setup script của Cloud environment** (từ 2026-12-07) — phiên Cloud mới (kể cả agent trong worktree riêng) không cần `apt-get install` lại; chỉ cần `service mysql start` nếu service chưa chạy. Tự cài thủ công chỉ khi chạy ngoài Cloud environment này.
  2. `cp .env.testing.example .env.testing` (đặt `APP_KEY`, `DATABASE_URL` trỏ DB test, tách khỏi DB dev) — mỗi worktree/checkout cần file này riêng vì không được track git. Rồi `cargo test`. CI dùng biến `DATABASE_URL` của service MySQL.
  3. Không tạo bảng trong test (`CREATE TABLE` commit transaction) — dùng migration; không hardcode id tự tăng.
- CI: `.github/workflows/be-ci.yml` (ở gốc repo, chạy khi PR/push đụng `app/be/**`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` với service `mysql:8` (`DATABASE_URL` dùng `root`). Workflow chỉ hoạt động khi nằm ở gốc repo, không đặt trong `app/be/.github`.
- Lưu file: Garage qua disk `s3` (`AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, `AWS_DEFAULT_REGION=garage`).
- `main.rs` dùng `mimalloc` làm global allocator (khuyến nghị chính thức cho server nhiều request đồng thời).
- Định dạng theo `rustfmt.toml` (`max_width = 120`); build dùng chung một `build-dir` qua `.cargo/config.toml`.
- Skill trong `.agents/skills/` (từ `laravel new --rust`) là tài liệu quy ước chung của framework — đọc skill liên quan (`database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, `writing-laravel-rust-apps`, `upgrading-laravel-rust`) khi làm việc ở mảng đó. Xem thêm `AGENTS.md`.

## Trước khi báo xong

- `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/` (gốc repo).
