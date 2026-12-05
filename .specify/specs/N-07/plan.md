# Kế hoạch triển khai: Tách route API theo làn

**Mã PBI**: N-07
**Liên kết spec**: .specify/specs/N-07/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99
- Framework: Laravel for Rust 0.1.6 (`Router`, `laravel::prelude::*`)
- Lưu trữ dữ liệu: không đụng
- Kiểm thử: `cargo test` (test hiện có `tests/api.rs`), `cargo run -- route:list` so sánh trước/sau
- Ràng buộc khác: không đổi route; không thêm dependency

Baseline `route:list` (trước khi đổi): `GET|HEAD /api/health`, `POST /broadcasting/auth`, `GET|POST|HEAD /_workflow/resume`.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`. Đối chiếu `CLAUDE.md`: không đụng quyết định nghiệp vụ đã chốt; fmt/clippy/test phải qua.

## Giai đoạn 0 — Kết quả nghiên cứu

Không có điểm NEEDS CLARIFICATION nên không tạo `research.md`. Quyết định: dùng `src/routes/api.rs` làm file cha khai báo `pub mod` các làn, thư mục `src/routes/api/` chứa module con (kiểu module không cần `mod.rs`, khớp với gợi ý trong docs/lo-trinh.md). Mỗi module có `pub fn routes(route: &mut Router)` rỗng.

Tên module theo làn: A `accounts`, B `brand`, C `menu`, D `tables`, E `overrides`, F `customer`, H `orders`, S `service`, K `kds`, G `calls`, RT `realtime`, R `reports`, Q `pricing`, P `approvals`.

## Giai đoạn 1 — Thiết kế

Không có mô hình dữ liệu hay hợp đồng API mới.

## Cấu trúc dự án dự kiến

- Sửa `app/be/src/routes/api.rs`: khai báo 14 module, `routes()` gọi `health` rồi `module::routes(route)` lần lượt.
- Tạo `app/be/src/routes/api/{accounts,brand,menu,tables,overrides,customer,orders,service,kds,calls,realtime,reports,pricing,approvals}.rs`, mỗi file có doc comment tên làn và hàm `routes` rỗng.
- Cập nhật `app/be/CLAUDE.md` (quy ước module theo làn) và `docs/lo-trinh.md`.

## Rủi ro & ngoại lệ có lý do

- Hàm rỗng có tham số không dùng có thể bị clippy cảnh báo (`_route`); dùng `_route` để tránh.
