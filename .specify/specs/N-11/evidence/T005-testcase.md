# Test case T005 — `app/be/tests/seeders.rs`

| Test | Input | Expected | Kết quả |
|---|---|---|---|
| seed_tao_du_du_lieu_mau | DB sạch + `seeders::database` | 1 brand, 2 chi nhánh `auto_confirm=false`, 4 user (mỗi vai trò 1, active), 4 user_branches, owner 0 phân công | CHƯA CHẠY |
| mat_khau_mau_duoc_bam | sau seed | 4 mật khẩu khác `password`, `hash::check` đúng | CHƯA CHẠY |
| chay_lai_seed_khong_tao_trung | seed 2 lần | số lượng vẫn 1/2/4/4 | CHƯA CHẠY |

Lý do chưa chạy: môi trường không có tài khoản MySQL cho test (`DATABASE_URL`/`.env.testing`); yêu cầu tạo user/DB bằng root bị hệ thống từ chối. Đã qua: `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (biên dịch cả test).
Cần chạy: `cd app/be && cargo test --test seeders` rồi `cargo run -- migrate:fresh --seed`.
