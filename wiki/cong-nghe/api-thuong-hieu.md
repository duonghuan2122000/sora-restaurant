---
title: API thông tin thương hiệu
date: 2026-12-05
tags: [cong-nghe, thuong-hieu, b-01]
sources: [.specify/specs/B-01/spec.md, .specify/specs/B-01/plan.md, .specify/specs/B-01/evidence/T004-testcase.md, app/be/src/http/handlers/brand.rs, app/be/src/routes/web.rs, app/be/tests/brand.rs]
---

# API thông tin thương hiệu

Hạng mục B-01. Dữ liệu ở bảng `brand_settings` (một bản ghi, xem [[mo-hinh-du-lieu]]). Phân quyền theo [[kiem-vai-tro]].

| Route | Nhóm | Ai | Hành vi |
|---|---|---|---|
| `GET /api/brand` | `api` (không session) | mọi người | trả `name, logo_url, cover_url, brand_color`; chưa có bản ghi thì cả 4 là `null` (200) |
| `PUT /brand` | `web` (session + CSRF) | chỉ Owner (`require_roles(OWNER)`) | thay toàn bộ 4 trường, trả bản ghi sau lưu |

- Validate: `name` bắt buộc ≤ 100; `brand_color` dạng `#RRGGBB`; `logo_url`/`cover_url` ≤ 500, rỗng/khoảng trắng hoặc bỏ trường = xóa (NULL). Sai → 422 `validation_failed` kèm `errors.<trường>`, dữ liệu cũ giữ nguyên.
- Upsert: không có dòng thì INSERT, có thì UPDATE dòng id nhỏ nhất; luôn một bản ghi.
- Quyết định tự chọn: lưu thay toàn bộ (không patch từng phần); đọc khi trống trả 200 chứ không 404.
- FE: màn quản trị `/admin/brand` (B-02, `views/admin/BrandView.vue`, `lib/brand.ts`, chỉ Owner); PDF standee (D-08) sẽ dùng logo/tên từ API này.
