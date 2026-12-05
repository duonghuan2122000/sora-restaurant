# Quickstart: N-09

1. `cd app/be && cargo run -- migrate` trên DB sạch.
2. Đối chiếu cột `users`, `user_branches` với data-model.md.
3. `cargo test` (cần `.env.testing` trỏ MySQL test).
4. `cargo run -- migrate:rollback` rồi `migrate` lại.
