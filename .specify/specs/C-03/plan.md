# Kế hoạch triển khai: Lưu trữ món ăn của menu chung

**Mã PBI**: C-03
**Liên kết spec**: .specify/specs/C-03/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Rust 1.99, Laravel for Rust 0.1.6 (`app/be`), MySQL, kiểm thử `cargo test` (`.refresh_database()`).
- Không có route mới; chỉ migration, service/struct món, nối `count_items`.

## Kiểm tra theo hiến pháp dự án

| Nguyên tắc | Tuân thủ? | Ghi chú |
| --- | --- | --- |
| Tiền là số nguyên VNĐ | ✅ | `price`, `compare_price` bigint unsigned |
| Không multi-tenant | ✅ | `branch_id` nullable (null = chung) |
| Xóa mềm (BR-10) | ✅ | `deleted_at` |
| Không đổi quyết định đã chốt | ✅ | |

## Giai đoạn 0/1

`research.md`, `data-model.md`, `quickstart.md`. Không có `contracts/` (không có API).

## Cấu trúc dự kiến

```
app/be/database/migrations/2026_12_05_000009_create_menu_items_table.rs (mới)
app/be/src/services/menu_items.rs   (mới: MenuItem, hằng, count_in_category, soft_delete, name_taken)
app/be/src/services/categories.rs   (count_items đếm thật)
app/be/src/services/mod.rs
app/be/tests/menu_items.rs          (mới: DB + xóa danh mục còn món → 409)
```

## Rủi ro

- Môi trường có thể thiếu MySQL/registry cargo; nếu vậy ghi nhận không chạy được test.
