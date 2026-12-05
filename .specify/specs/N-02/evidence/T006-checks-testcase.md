# Test case T006 — kiểm tra chất lượng backend

| Lệnh (toolchain stable 1.97, `--ignore-rust-version`) | Expected | Actual | Kết quả |
|---|---|---|---|
| `cargo fmt --check` | không lỗi | không lỗi | PASS |
| `cargo clippy --all-targets` | không cảnh báo | không cảnh báo | PASS |
| `cargo test` | test hiện có qua; 2 test Garage `ignored` | 1 passed, 2 ignored | PASS |

Log: `T006-cargo-test.log`. Chưa chạy được bằng toolchain 1.99 chỉ định (rustup lỗi cài trong sandbox); cần CI/máy dev xác nhận lại.
