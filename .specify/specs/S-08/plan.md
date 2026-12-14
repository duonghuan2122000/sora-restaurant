# Plan S-08
- Thêm `reopen` vào `app/be/src/http/handlers/table_sessions.rs` (transaction, `FOR UPDATE`, cửa sổ tính bằng SQL `NOW()` như `index`).
- Route trong `app/be/src/routes/web.rs`, nhóm `MANAGEMENT` + `require_branch`.
- Test `app/be/tests/reopen_session.rs`.
