# Kế hoạch triển khai: CI backend

**Mã PBI**: N-19
**Liên kết spec**: .specify/specs/N-19/spec.md

## Ngữ cảnh kỹ thuật
- GitHub Actions, runner ubuntu-latest, service `mysql:8`.
- Rust 1.99 (khớp `app/be/rust-toolchain.toml`), cache bằng `Swatinem/rust-cache`.
- Test dùng `.refresh_database()` (N-06): cần user có quyền tạo DB, dùng `root` của service.
- Biến môi trường test: `DATABASE_URL`, `APP_KEY`, `REVERB_APP_SECRET` (không có `.env.testing` trong CI).

## Quyết định
- Scaffold đã có `app/be/.github/workflows/ci.yml` nhưng GitHub chỉ đọc workflow ở **gốc repo** nên nó không chạy. Chuyển thành `.github/workflows/be-ci.yml`, `working-directory: app/be`, lọc `paths` theo `app/be/**`.
- Lint với `-D warnings`; thứ tự fmt → clippy → test.
- Hủy lần chạy cũ của cùng PR (`concurrency`).

## Kiểm tra hiến pháp
Không có constitution; tuân thủ CLAUDE.md (không đổi nghiệp vụ).

## File
- `.github/workflows/be-ci.yml` (chuyển từ `app/be/.github/workflows/ci.yml`)
- `app/be/CLAUDE.md` (ghi chú CI)

## Rủi ro
- Không chạy được Actions/MySQL/rustc 1.99 trong môi trường này; xác minh đầy đủ chỉ có khi PR chạy trên GitHub.
