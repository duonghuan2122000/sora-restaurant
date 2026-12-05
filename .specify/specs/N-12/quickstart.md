# Khởi động nhanh N-12

```sh
cd app/be
cargo test --test errors
cargo fmt --check && cargo clippy --all-targets
```

Thử tay: `curl -i http://127.0.0.1:8000/api/khong-co` → 404 `{"code":"not_found",...}`; `POST /api/auth/login` thiếu email → 422 có `errors.email`.
