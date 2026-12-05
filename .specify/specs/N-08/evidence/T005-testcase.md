# Test case: T005 — Hoàn tác và chạy lại migration (FR-006)

| # | Kịch bản | Lệnh | Kỳ vọng | Kết quả |
|---|----------|------|---------|---------|
| 1 | Chạy migration lần đầu | `cargo run -- migrate` | `2 migrations ran` (brand_settings, branches) | PASS |
| 2 | Hoàn tác + chạy lại | `cargo run -- migrate:fresh` | Drop toàn bộ bảng, chạy lại từ đầu, `4 migrations ran` (gồm cả users, jobs có trước), không lỗi | PASS |

**Ghi chú**: framework không cung cấp `migrate:rollback` cho từng migration (migration trong dự án này tiến-only, theo `app/be/CLAUDE.md`/`AGENTS.md`). FR-006 ("hoàn tác rồi chạy lại") được xác minh qua `migrate:fresh` (drop toàn bộ + chạy lại), là cách "hoàn tác" khả dụng duy nhất của framework cho migration tiến-only.

Log đầy đủ: `T005-rollback-migrate.log`.
