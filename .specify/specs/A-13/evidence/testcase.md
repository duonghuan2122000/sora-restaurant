# Test case A-13

Chạy: `cargo test --test auth_throttle` (9 test qua, gồm `counters_live_in_the_shared_database_store`); toàn bộ `cargo test`: 26 nhóm test ok, 0 fail.
Log: auth-throttle-tests-result.log, full-suite-result.log. Không có ảnh chụp (BE thuần, không UI). `cargo fmt`/`clippy` không chạy được trong môi trường (thiếu component toolchain).
