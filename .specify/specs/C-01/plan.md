# Kế hoạch triển khai: Danh mục thực đơn

**Mã PBI**: C-01
**Liên kết spec**: .specify/specs/C-01/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`app/be`)
- Framework: Laravel for Rust 0.1.6 — migration `schema().create`, `db::query!`, `laravel::input` + `ValidRequest`, `require_roles(OWNER)` (A-04), `ApiError` (N-12), `audit` (N-10).
- Lưu trữ: MySQL, bảng mới `categories` (xóa mềm `deleted_at`).
- Kiểm thử: `cargo test` (MySQL thật, `.refresh_database()`), `tests/categories.rs` + unit test hàm thuần (kiểm tra khung giờ/tên).
- Ràng buộc: route cần session nằm nhóm `web` (`src/routes/web.rs`); tiền không liên quan; thông báo tiếng Việt.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` gốc và `app/be/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant | ✅ | Không cột tenant; `branch_id` nullable (null = chung) theo `docs/nghiep-vu.md` bảng dữ liệu |
| Menu chung do Owner quản lý | ✅ | Chỉ `OWNER` |
| Lỗi JSON `{code,message,errors}` tiếng Việt | ✅ | 422 / 409 / 404 / 403 / 401 |
| Xóa mềm cho danh mục (BR-10) | ✅ | `deleted_at` |
| fmt/clippy/test qua | ✅ | Bước kiểm tra cuối |

Sau thiết kế: không đổi — ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: `data-model.md`.
- Hợp đồng: `contracts/api.md`.
- Chạy thử: `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/database/migrations/2026_12_05_000008_create_categories_table.rs  (mới)
app/be/src/services/categories.rs        (mới: kiểm tên, khung giờ, điểm đếm món)
app/be/src/services/mod.rs               (khai báo module)
app/be/src/http/handlers/categories.rs   (mới: index/show/store/update/destroy)
app/be/src/http/handlers/mod.rs
app/be/src/routes/web.rs                 (nhóm require_roles(OWNER))
app/be/tests/categories.rs               (mới)
docs/nghiep-vu.md                        (ghi khung giờ qua nửa đêm, nếu cần)
```

## Rủi ro & ngoại lệ có lý do

- Bảng `menu_items` chưa có (C-03): điểm đếm món `count_items(category_id)` trả 0 hiện tại; C-03 phải nối vào bảng thật (ghi chú trong code + tasks). Kiểm thử chứng minh quy tắc bằng hàm kiểm tra thuần nhận số món.
- Framework beta: nếu API nào khác tài liệu, đọc `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/`.
