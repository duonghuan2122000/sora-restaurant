# Khởi động nhanh: A-01 — Đăng nhập

Chạy backend (xem `app/be/CLAUDE.md`), có ít nhất một user `active` với phone hoặc email, và `user_branches` nếu muốn thấy chi nhánh.

## Đăng nhập bằng số điện thoại

```bash
curl -c jar.txt -H 'Accept: application/json' http://127.0.0.1:8000/auth/csrf
curl -b jar.txt -c jar.txt -H 'Accept: application/json' -H 'Content-Type: application/json' \
  -d '{"login":"0901234567","password":"..."}' http://127.0.0.1:8000/auth/login
```

## Thông tin người đang đăng nhập

```bash
curl -b jar.txt -H 'Accept: application/json' http://127.0.0.1:8000/auth/me
```

## Đăng xuất

```bash
curl -b jar.txt -c jar.txt -X POST -H 'Accept: application/json' http://127.0.0.1:8000/auth/logout
```

Kỳ vọng: sai mật khẩu hoặc tài khoản `active = false` → 422, `code = invalid_credentials`; chưa đăng nhập → 401 `unauthenticated`.
