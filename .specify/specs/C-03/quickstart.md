# Quickstart C-03

```sh
cd app/be
cargo run -- migrate        # tạo bảng menu_items
cargo test menu_items       # test món + xóa danh mục còn món
cargo test categories
cargo fmt --check && cargo clippy --all-targets
```
