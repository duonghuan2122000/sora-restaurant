# Test case N-07

| # | Input | Expected | Actual | Kết quả |
|---|---|---|---|---|
| 1 | `cargo run -- route:list` trước và sau khi tách | Hai danh sách giống hệt (`route-list-truoc.txt` vs `route-list-sau.txt`) | `diff` rỗng | PASS |
| 2 | `GET /api/health` (`cargo test`, `tests/api.rs::health_returns_ok`) | 200, `status = ok` | 1 passed | PASS |
| 3 | 14 module rỗng trong `app/be/src/routes/api/` | Mỗi làn A,B,C,D,E,F,H,S,K,G,RT,R,Q,P một file | 14 file | PASS |
| 4 | `cargo fmt --check`, `cargo clippy --all-targets` | Không lỗi/cảnh báo | Sạch | PASS |

Log: `test-output.txt`.
