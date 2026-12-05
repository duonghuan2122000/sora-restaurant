# Khởi động nhanh: N-10

```sh
cd app/be
cargo run -- migrate
cargo test audit_logs
cargo fmt --check && cargo clippy --all-targets
```

Dùng trong code:

```rust
use sora_restaurant::audit::{self, AuditEntry};

audit::record(
    AuditEntry::new("price.update", "menu_item")
        .user(user.id).branch(branch_id).entity_id(item_id)
        .before(json!({"price": 50000})).after(json!({"price": 55000})),
)
.await?;
```
