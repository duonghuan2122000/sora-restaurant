# Sora Restaurant — Backend

API JSON viết bằng [Laravel for Rust](https://laravel.com/rust/docs/installation) **0.1.6** (beta), MySQL, lưu file trên Garage (S3), WebSocket qua Laravel Reverb. Frontend nằm riêng ở `../fe`.

## Yêu cầu

- Rust 1.99 trở lên (`rust-toolchain.toml` ghim 1.99; rustup tự cài khi chạy cargo)
- MySQL 8
- Garage (S3) và Reverb khi dùng tới upload và realtime
- Tùy chọn: Laravel CLI (`laravel dev`, `laravel migrate`). Không có CLI thì chạy lệnh qua `cargo run -- <lệnh>`.

## Chạy

```sh
cp .env.example .env
cargo run -- key:generate      # tạo APP_KEY
cargo run                      # server tại http://127.0.0.1:8000
curl http://127.0.0.1:8000/api/health
```

| Lệnh | Việc |
| --- | --- |
| `cargo run` | Chạy server |
| `cargo run -- route:list` | Liệt kê route |
| `cargo run -- migrate` | Chạy migration |
| `cargo run -- queue:work` | Queue worker (broadcasting đi qua queue) |
| `cargo run -- reverb:start` | Máy chủ WebSocket Reverb |
| `cargo test` | Chạy test (cần MySQL test, xem `CLAUDE.md`; `cp .env.testing.example .env.testing`) |

## Cấu trúc

| Đường dẫn | Nội dung |
| --- | --- |
| `src/app.rs` | Cấu hình ứng dụng: migration, route API, kênh broadcasting |
| `src/routes/api.rs` | Route API (tiền tố `/api`) |
| `src/routes/channels.rs` | Kênh private/presence, phục vụ `POST /broadcasting/auth` |
| `src/http/handlers/` | Handler; hiện có `health` |
| `src/config/` | `database.rs` (MySQL từ `DATABASE_URL`), `cors.rs` (cho phép `FRONTEND_URL`) |
| `src/testing.rs` | Ứng dụng cho test |
| `database/migrations/` | Migration (nhúng vào binary lúc build) |
| `tests/` | Test tích hợp |

Tài liệu framework đúng phiên bản nằm trong crate: `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/`.
