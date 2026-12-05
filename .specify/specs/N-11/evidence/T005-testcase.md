# Test case T005 — `app/be/tests/seeders.rs`

| Test | Input | Expected | Kết quả |
|---|---|---|---|
| seed_tao_du_du_lieu_mau | DB sạch + `seeders::database` | 1 brand, 2 chi nhánh `auto_confirm=false`, 4 user (mỗi vai trò 1, active), 4 user_branches, owner 0 phân công | ✅ qua |
| mat_khau_mau_duoc_bam | sau seed | 4 mật khẩu khác `password`, `hash::check` đúng | ✅ qua |
| chay_lai_seed_khong_tao_trung | seed 2 lần | số lượng vẫn 1/2/4/4 | ✅ qua |

Đã chạy trên MariaDB cục bộ (user `sora`, DB `sora_restaurant_test`):

```
$ cargo test --test seeders
running 3 tests
test seed_tao_du_du_lieu_mau ... ok
test chay_lai_seed_khong_tao_trung ... ok
test mat_khau_mau_duoc_bam ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Đã xác minh `cargo run -- migrate:fresh --seed` trên DB `sora_restaurant` (dùng tạm, đã xóa sau khi kiểm tra): tạo đúng 2 chi nhánh (`Sora Quận 1`, `Sora Quận 3`), 4 user (`owner|manager|staff|kitchen@sora.test`). Chạy lại `db:seed` không tạo trùng (vẫn 2 chi nhánh / 4 user).

Toàn bộ `cargo test` của repo (tất cả làn, không chỉ seeders), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đều qua.
