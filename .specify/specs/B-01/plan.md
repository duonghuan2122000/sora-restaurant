# Kế hoạch triển khai: B-01

**Spec**: [spec.md](spec.md)

## Kỹ thuật

- BE Laravel for Rust, bảng `brand_settings` đã có (N-08); không thêm migration.
- Đọc công khai: `GET /api/brand` (nhóm `api`, không session) trong `src/routes/api/brand.rs`.
- Sửa: `PUT /brand` (nhóm `web`: session + CSRF, giống `/uploads/*`) bọc `require_roles(OWNER)` trong `src/routes/web.rs`. Trả 200 với bản ghi sau khi lưu.
- Handler `src/http/handlers/brand.rs`: `show`, `update`. Input `#[laravel::input]`: `name` required max 100; `logo_url`, `cover_url` `Option<String>` max 500; `brand_color` `Option<String>` kiểm `#RRGGBB` thủ công, 422 theo trường. Chuỗi rỗng/chỉ khoảng trắng của trường tùy chọn thành NULL.
- Upsert: nếu chưa có dòng thì INSERT, ngược lại UPDATE dòng có id nhỏ nhất, qua `db::query!`.
- Test `tests/brand.rs` (MySQL thật).
- Cập nhật docs/nghiep-vu.md (hợp đồng API ngắn), wiki.
