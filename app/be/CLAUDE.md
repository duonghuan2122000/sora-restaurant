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

- Migration đặt thẳng trong `database/migrations/` (không thư mục con), schema dump (squash) trong `database/schema/`; cả hai được nhúng vào binary lúc build (`.with_migrations`/`.with_schema` trong `src/app.rs`) và `build.rs` theo dõi hai thư mục này để Cargo build lại khi có file mới.
- `REVERB_APP_SECRET` phải có giá trị, nếu trống thì app không khởi động (kể cả `key:generate`).
- Khi có migration đầu tiên: bật `.refresh_database()` trong `src/testing.rs` và cấu hình MySQL cho test.
- Lưu file: Garage qua disk `s3` (`AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, `AWS_DEFAULT_REGION=garage`).
- `main.rs` dùng `mimalloc` làm global allocator (khuyến nghị chính thức cho server nhiều request đồng thời).
- Định dạng theo `rustfmt.toml` (`max_width = 120`); build dùng chung một `build-dir` qua `.cargo/config.toml`.
- Skill trong `.agents/skills/` (từ `laravel new --rust`) là tài liệu quy ước chung của framework — đọc skill liên quan (`database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, `writing-laravel-rust-apps`, `upgrading-laravel-rust`) khi làm việc ở mảng đó. Xem thêm `AGENTS.md`.

## Trước khi báo xong

- `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/` (gốc repo).
