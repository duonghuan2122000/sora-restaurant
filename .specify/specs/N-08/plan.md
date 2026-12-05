# Kế hoạch triển khai: Lưu trữ thương hiệu và chi nhánh

**Mã PBI**: N-08
**Liên kết spec**: .specify/specs/N-08/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust 1.99, Laravel for Rust 0.1.6 |
| Framework / Thư viện chính | `laravel` crate (schema builder, migrations) |
| Lưu trữ dữ liệu | MySQL/MariaDB (`database-mysql` feature) |
| Kiểm thử | `cargo test`, feature test dùng `.refresh_database()` trên MySQL test |
| Nền tảng triển khai | Không đổi (server Rust hiện có) |
| Ràng buộc hiệu năng | Không áp dụng (chỉ migration, chưa có endpoint) |
| Ràng buộc khác | Không cột `tenant_id`; phạm vi chỉ 2 bảng `brand_settings`, `branches`, chưa có API/màn hình |

## Kiểm tra theo hiến pháp dự án (trước thiết kế)

Không có `.specify/memory/constitution.md` trong repo — áp dụng các quyết định đã chốt trong `CLAUDE.md` gốc làm ràng buộc bắt buộc:

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant (không cột tenant) | ✅ | Cả hai bảng không có `tenant_id` |
| `branches.auto_confirm` mặc định `false` | ✅ | `.default(false)` ở migration |
| Tiền là số nguyên VNĐ | ✅ (không áp dụng) | Hạng mục này không có cột tiền |
| Migration tiến-only, đặt thẳng `database/migrations/` | ✅ | Theo đúng cấu trúc file hiện có |

## Giai đoạn 0 — Kết quả nghiên cứu

Xem chi tiết tại `research.md`. Tóm tắt các quyết định chính:

- **Quyết định**: `opening_hours`, `holidays` lưu dạng cột `json` tự do. **Lý do**: cấu trúc do B-05 quy định sau. **Phương án khác**: tách bảng riêng — vượt phạm vi.
- **Quyết định**: `status` dùng `enumeration(["active","paused","closed"])`, default `active`. **Lý do**: khớp FR-005, DB tự chặn giá trị sai. **Phương án khác**: `string` tự do + validate ứng dụng — bị loại.
- **Quyết định**: `code` là `string().unique()`, không ép định dạng slug ở N-08. **Lý do**: B-03 sẽ validate chi tiết dạng an toàn URL. **Phương án khác**: không có.
- **Quyết định**: `auto_confirm` default `false`, `ordering_enabled` default `true`. **Lý do**: khớp FR-004 và quyết định đã chốt. **Phương án khác**: không có.
- **Quyết định**: không `INSERT` sẵn dòng `brand_settings`. **Lý do**: thuộc trách nhiệm B-01/N-11. **Phương án khác**: seed sẵn — bị loại vì lẫn trách nhiệm.
- **Quyết định**: 2 migration riêng, đặt thẳng `database/migrations/`. **Lý do**: khớp quy ước file hiện có. **Phương án khác**: 1 migration chung — bị loại.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: xem `data-model.md` — cột chi tiết 2 bảng `brand_settings`, `branches`.
- **Hợp đồng giao diện**: không có (`contracts/` không tạo) — hạng mục này không có API/endpoint, chỉ migration.
- **Kịch bản khởi động nhanh**: xem `quickstart.md`.

## Kiểm tra theo hiến pháp dự án (sau thiết kế)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant | ✅ | Không đổi so với trước thiết kế |
| `auto_confirm` mặc định `false` | ✅ | Giữ nguyên |
| Phạm vi đúng 1 hạng mục, dưới 4 giờ | ✅ | Chỉ 2 migration + test, không lấn sang B-01/B-03/B-05 |

## Cấu trúc dự án dự kiến

```text
app/be/database/migrations/
  2026_12_05_000003_create_brand_settings_table.rs   (mới)
  2026_12_05_000004_create_branches_table.rs          (mới)
app/be/tests/
  brand_settings_and_branches.rs                       (mới — feature test migration + ràng buộc)
.specify/specs/N-08/evidence/
  (bằng chứng test — tạo ở bước implement)
```

## Rủi ro & ngoại lệ có lý do

- Không có rủi ro/ngoại lệ đáng kể — hạng mục chỉ tạo bảng, không có logic nghiệp vụ phức tạp.
