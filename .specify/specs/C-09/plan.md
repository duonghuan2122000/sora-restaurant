# Kế hoạch triển khai: Nhóm tùy chọn món ăn (option_groups, options)

**Mã PBI**: C-09
**Liên kết spec**: .specify/specs/C-09/spec.md
**Ngày tạo**: 2026-12-06

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`rust-toolchain.toml`).
- Framework / Thư viện chính: Laravel for Rust `0.1.6`, JSON API only.
- Lưu trữ dữ liệu: MySQL, migration forward-only trong `app/be/database/migrations/`.
- Kiểm thử: `cargo test` — feature test HTTP (`app.get/post/put/delete`) + unit test rule trong `src/services/`.
- Nền tảng triển khai: không đổi so với hiện tại.
- Ràng buộc hiệu năng: không có yêu cầu đặc biệt, khối lượng dữ liệu nhỏ (nhóm/lựa chọn dùng chung).
- Ràng buộc khác: không có cột `branch_id`/tenant (quyết định đã chốt); giá là số nguyên VNĐ.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md` trong repo. Đối chiếu với các quyết định đã chốt trong `CLAUDE.md` gốc:

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, không cột tenant | ✅ | `option_groups`/`options` không có `branch_id` |
| Giá là số nguyên VNĐ | ✅ | `price_delta` kiểu integer, ràng buộc ≥ 0 |
| Chỉ Owner quản lý menu chung | ✅ | Route nhóm `require_roles(OWNER)` |
| Xóa mềm, giữ lịch sử đơn | ✅ | `deleted_at` ở cả hai bảng, giống `categories` |

## Giai đoạn 0 — Kết quả nghiên cứu

Xem chi tiết tại `research.md`. Không còn điểm `NEEDS CLARIFICATION`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: xem `data-model.md`.
- Hợp đồng giao diện: xem `contracts/option-groups.md`.
- Kịch bản khởi động nhanh: xem `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/database/migrations/2026_12_06_000001_create_option_groups_table.rs   (mới)
app/be/database/migrations/2026_12_06_000002_create_options_table.rs         (mới)
app/be/src/services/option_groups.rs                                        (mới — rule: tên, min/max, ensure_deletable nếu cần)
app/be/src/http/handlers/option_groups.rs                                    (mới — index/store/show/update/destroy nhóm + options lồng trong cùng resource)
app/be/src/routes/web.rs                                                     (sửa — thêm route menu/option-groups trong group OWNER)
app/be/src/http/handlers/mod.rs (hoặc tương đương)                           (sửa — khai báo module mới nếu cần)
app/be/tests/option_groups.rs                                                (mới — feature test)
```

Theo mẫu `categories.rs` (service + handler + test) đã có ở C-01; không tạo thêm file/thư mục ngoài nhu cầu.

## Rủi ro & ngoại lệ có lý do

- Rủi ro: lồng tài nguyên "lựa chọn" bên trong "nhóm" (`/menu/option-groups/{group}/options/...`) — xử lý bằng kiểm tra `group_id` khớp URL trong handler, trả `404` nếu lệch, tương tự cách `branch_item_overrides` kiểm `branch` trong URL.
- Không có ngoại lệ vi phạm nguyên tắc dự án.
