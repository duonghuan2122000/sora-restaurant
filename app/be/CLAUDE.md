@AGENTS.md

# Backend — `app/be`

Xem `CLAUDE.md` ở gốc repo cho tổng quan dự án, nghiệp vụ và quyết định đã chốt; `wiki/index.md` cho tri thức sâu hơn.

- **Laravel for Rust `=0.1.6`** (beta, ghim cứng trong `Cargo.toml`), features `database-mysql`, `s3`, `reverb`. Rust 1.99 (`rust-toolchain.toml`).
- **Chỉ là API JSON**, không dùng Inertia/React. Route trong `src/routes/api.rs` (tự có tiền tố `/api`); kênh broadcasting trong `src/routes/channels.rs` (`POST /broadcasting/auth`).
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

- Migration đặt thẳng trong `database/migrations/` (không thư mục con); `build.rs` theo dõi thư mục này.
- `REVERB_APP_SECRET` phải có giá trị, nếu trống thì app không khởi động (kể cả `key:generate`).
- Khi có migration đầu tiên: bật `.refresh_database()` trong `src/testing.rs` và cấu hình MySQL cho test.
- Lưu file: Garage qua disk `s3` (`AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, `AWS_DEFAULT_REGION=garage`).

## Trước khi báo xong

- `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/` (gốc repo).
