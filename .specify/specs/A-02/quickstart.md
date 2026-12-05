# Quickstart: A-02 — Giới hạn số lần đăng nhập sai

## Test tự động

```sh
cd app/be
cargo test --test auth_throttle
```

## Thử tay

```sh
cargo run -- migrate:fresh --seed && cargo run
# 5 lần sai → 422; lần 6 (kể cả đúng mật khẩu) → 429 + Retry-After
for i in 1 2 3 4 5 6; do
  curl -s -i -X POST http://127.0.0.1:8000/auth/login \
    -H 'Accept: application/json' -H 'Content-Type: application/json' \
    -d '{"login":"staff@sora.test","password":"sai"}' | grep -E 'HTTP/|Retry-After|"code"'
done
```

Chờ ~3 phút (hoặc khởi động lại server với cache `memory`) để có lại 1 lượt.
