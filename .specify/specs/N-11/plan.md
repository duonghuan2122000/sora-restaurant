# Kế hoạch triển khai: Dữ liệu mẫu ban đầu

**Mã PBI**: N-11
**Liên kết spec**: .specify/specs/N-11/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Rust 1.99, Laravel for Rust 0.1.6, MySQL; kiểm thử `cargo test` với `.refresh_database()`.
- Seeder dùng `#[seeder]` của framework, đặt trong `app/be/database/seeders/`, mount thành module `seeders` ở `src/lib.rs`; seeder mặc định `database` chỉ gọi lần lượt các seeder làn.
- Chạy một lệnh: `cargo run -- migrate:fresh --seed` (hoặc `migrate --seed` trên DB sạch).
- Không API, không cột tenant, không đổi migration.

## Kiểm tra theo hiến pháp dự án

Không có constitution; áp dụng `CLAUDE.md`: không multi-tenant (đạt), `auto_confirm=false` (đạt), vai trò đúng 4 giá trị (đạt), seeder mỗi làn một file + seeder tổng chỉ gọi lần lượt (đạt, theo `docs/lo-trinh.md`). Sau thiết kế: vẫn đạt.

## Giai đoạn 0 — Nghiên cứu: xem `research.md`

## Giai đoạn 1 — Thiết kế: `data-model.md`, `quickstart.md` (không có contracts vì không có API)

## Cấu trúc dự án dự kiến

```text
app/be/database/seeders/mod.rs        (mới: seeder tổng `database`, re-export)
app/be/database/seeders/branches.rs   (mới: brand_settings + 2 chi nhánh, idempotent)
app/be/database/seeders/users.rs      (mới: 4 người dùng + user_branches, idempotent)
app/be/src/lib.rs                     (thêm mod seeders)
app/be/tests/seeders.rs               (mới)
app/be/CLAUDE.md, docs/...            (ghi lệnh seed + mật khẩu mẫu)
```

## Rủi ro & ngoại lệ có lý do

- `brand_settings` không có khóa duy nhất → idempotent bằng kiểm tra "đã có bản ghi nào chưa" trước khi chèn.
- `user_branches` unique (user_id, branch_id) → chèn bỏ qua nếu đã có.
- Môi trường chưa có MySQL cục bộ → nếu không dựng được, chỉ xác minh build/clippy và ghi rõ test chưa chạy.
- Model `Branch`/`BrandSetting` chưa có → dùng query builder/`db::query!` thay vì tạo model mới (giữ phạm vi nhỏ).
