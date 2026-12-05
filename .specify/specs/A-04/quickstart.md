# Chạy thử nhanh: A-04

```sh
cd app/be
cargo test --test roles          # tích hợp: owner/manager qua, staff/kitchen 403, khách 401, vai trò lạ 403
cargo test --lib roles           # unit: bảng allows()
```

Khai báo cho nhóm route mới (trong `src/routes/web.rs` hoặc module làn):

```rust
use crate::http::middleware::roles::{require_roles, SERVICE};

route.middleware(require_roles(SERVICE)).group(|route| {
    route.get("/service/rounds", service::rounds);
});
```
