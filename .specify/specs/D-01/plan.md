# Kế hoạch triển khai: Khu vực của chi nhánh

**Mã PBI**: D-01
**Liên kết spec**: .specify/specs/D-01/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99, Laravel for Rust 0.1.6
- Lưu trữ dữ liệu: MySQL, migration trong `app/be/database/migrations/`
- Kiểm thử: `cargo test` (test tích hợp `tests/areas.rs`, test đơn vị trong `services/areas.rs`)
- Nền tảng: API JSON, session cookie
- Ràng buộc: hạng mục BE, dưới 4 giờ

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md`:

| Nguyên tắc | Tuân thủ? | Ghi chú |
| --- | --- | --- |
| Dữ liệu vận hành gắn `branch_id`, không tenant | ✅ | |
| Manager chỉ chi nhánh được giao (A-05) | ✅ | `require_branch` |
| Không đụng nghiệp vụ đã chốt | ✅ | |

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: `data-model.md`
- Hợp đồng API: `contracts/areas.md`
- Kịch bản nhanh: `quickstart.md`

## Cấu trúc dự án dự kiến

- `app/be/database/migrations/2026_12_05_000009_create_areas_table.rs` (mới)
- `app/be/src/services/areas.rs` (mới)
- `app/be/src/http/handlers/areas.rs` (mới)
- `app/be/src/services/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs` (đăng ký)
- `app/be/tests/areas.rs` (mới)
- Cập nhật `docs/nghiep-vu.md` mục 8 (cột `name_key`).

## Rủi ro & ngoại lệ có lý do

- Cột `name_key` ngoài mô hình dữ liệu trong docs: để unique chặn race; ghi vào docs.
- Quy tắc "còn bàn không xóa" chưa kiểm được thật vì bảng bàn thuộc D-03; hàm đếm tạm trả 0.
