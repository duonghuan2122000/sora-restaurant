# Mô hình dữ liệu: N-08 — Lưu trữ thương hiệu và chi nhánh

Nguồn: `docs/nghiep-vu.md` mục 8.

## `brand_settings`

Một bản ghi duy nhất cho cả chuỗi (ràng buộc "chỉ 1 bản ghi" do tầng nghiệp vụ B-01 bảo đảm, không ràng buộc ở DB).

| Cột | Kiểu | Ràng buộc | Ghi chú |
| --- | --- | --- | --- |
| `id` | bigint, auto-increment | PK | |
| `name` | string | nullable | Tên thương hiệu |
| `logo_url` | string | nullable | |
| `cover_url` | string | nullable | Ảnh bìa |
| `brand_color` | string | nullable | Mã màu (hex) |
| `created_at`, `updated_at` | timestamp | nullable (`timestamps()`) | |

Không có cột `tenant_id` (quyết định đã chốt: không multi-tenant).

## `branches`

| Cột | Kiểu | Ràng buộc | Ghi chú |
| --- | --- | --- | --- |
| `id` | bigint, auto-increment | PK | |
| `code` | string | unique, not null | Dạng an toàn cho URL do B-03 validate chi tiết; N-08 chỉ đảm bảo duy nhất |
| `name` | string | not null | |
| `address` | string | nullable | |
| `phone` | string | nullable | |
| `opening_hours` | json | nullable | Cấu trúc do B-05 quy định |
| `holidays` | json | nullable | Cấu trúc do B-05 quy định |
| `ordering_enabled` | boolean | default `true` | Bật/tắt nhận món |
| `auto_confirm` | boolean | default `false` | Quyết định đã chốt ở CLAUDE.md gốc |
| `status` | enumeration(`active`,`paused`,`closed`) | default `active` | FR-005 |
| `created_at`, `updated_at` | timestamp | nullable (`timestamps()`) | |

Không có cột `tenant_id`.

## Quan hệ & chuyển trạng thái

- Không có quan hệ khóa ngoại ở hạng mục này (chưa có bảng nào tham chiếu `branches.id` được tạo trước N-08 ngoài phạm vi).
- `branches.status` không có máy trạng thái ràng buộc ở DB (chuyển `active ↔ paused ↔ closed` tự do); logic nghiệp vụ cho việc chuyển trạng thái (nếu có) thuộc hạng mục B-03 trở đi.
