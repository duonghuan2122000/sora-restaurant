# Danh sách Task: Nhóm tùy chọn món ăn (option_groups, options)

**Mã PBI**: C-09
**Nguồn**: plan.md, spec.md, data-model.md, contracts/option-groups.md, research.md

## Pha 1: Setup

- [X] T001 Tạo migration `app/be/database/migrations/2026_12_06_000001_create_option_groups_table.rs` (cột theo `data-model.md`: id, name, min_select, max_select, sort, deleted_at, timestamps; index `deleted_at`).
- [X] T002 Tạo migration `app/be/database/migrations/2026_12_06_000002_create_options_table.rs` (cột: id, group_id FK → option_groups, name, price_delta, sold_out, sort, deleted_at, timestamps; index `group_id`, `deleted_at`).

## Pha 2: Foundational

- [X] T003 Chạy `cd app/be && cargo run -- migrate` để áp dụng 2 migration trên, xác nhận không lỗi.

## Pha 3: User Story 1 - Owner quản lý nhóm tùy chọn & lựa chọn (Ưu tiên: P1)

**Mục tiêu**: Owner tạo/sửa/xóa nhóm tùy chọn và các lựa chọn bên trong, với ràng buộc dữ liệu hợp lệ (FR-001…FR-012).
**Tiêu chí kiểm thử độc lập**: Gọi đủ các endpoint ở `contracts/option-groups.md` bằng feature test, các kịch bản hợp lệ trả đúng mã trạng thái, các kịch bản vi phạm ràng buộc trả `422`/`404` như mô tả.

- [X] T004 [US1] Viết rule nhóm tùy chọn tại `app/be/src/services/option_groups.rs`: `clean_name` (1–60 ký tự, tái dùng giới hạn như `categories::NAME_MAX`), `clean_bounds(min_select, max_select)` (cả hai ≥ 0, min ≤ max), kèm unit test trong cùng file (theo mẫu `#[cfg(test)] mod tests` của `categories.rs`).
- [X] T005 [US1] Viết rule lựa chọn tại `app/be/src/services/option_groups.rs` (hoặc hàm riêng trong cùng file): `clean_price_delta(value)` (số nguyên ≥ 0), kèm unit test.
- [X] T006 [US1] Viết handler nhóm tùy chọn tại `app/be/src/http/handlers/option_groups.rs`: struct `OptionGroup` (Serialize: id, name, min_select, max_select, sort, options: Vec<Option>), `index` (GET /menu/option-groups, kèm options lồng), `show` (GET /menu/option-groups/{id}), `store` (POST, dùng `clean_name`/`clean_bounds`, trả 201), `update` (PUT từng phần), `destroy` (DELETE — xóa mềm nhóm **và** toàn bộ options bên trong trong 1 transaction/2 UPDATE liên tiếp), theo đúng phong cách `categories.rs` (merge draft, audit::record).
- [X] T007 [US1] Thêm vào cùng file `app/be/src/http/handlers/option_groups.rs`: `option_store` (POST /menu/option-groups/{group}/options, kiểm group tồn tại & chưa xóa, tự tăng `sort`), `option_update` (PUT /menu/option-groups/{group}/options/{id}, kiểm `group_id` khớp URL mới trả 200 nếu không trả 404), `option_reorder` (POST .../options/reorder, theo mẫu `categories::reorder`/`menu_rules::check_order`), `option_destroy` (DELETE — xóa mềm).
- [X] T008 [US1] Ghi nhật ký `option_group.create/update/delete` và `option.create/update/delete` bằng `audit::record`/`AuditEntry` trong các handler ở T006, T007 (theo đúng mẫu `category.*` trong `categories.rs`).
- [X] T009 [US1] Khai báo module `option_groups` trong `app/be/src/http/handlers/mod.rs` và `app/be/src/services/mod.rs` (nếu các mod.rs này tồn tại và liệt kê module theo tên, thêm dòng tương ứng).
- [X] T010 [US1] Đăng ký route tại `app/be/src/routes/web.rs`, trong nhóm `route.middleware(require_roles(OWNER))` cạnh `menu/categories` (import `option_groups` vào `use crate::http::handlers::{...}`): `GET/POST /menu/option-groups`, `GET/PUT/DELETE /menu/option-groups/{id}`, `POST/PUT/DELETE /menu/option-groups/{group}/options` và `/{id}`, `POST /menu/option-groups/{group}/options/reorder` — đúng đường dẫn trong `contracts/option-groups.md`.
- [X] T011 [P] [US1] Viết feature test tại `app/be/tests/option_groups.rs`: tạo nhóm hợp lệ (201), tạo nhóm thiếu tên/min>max (422), thêm lựa chọn hợp lệ và giá âm (422), sửa `sold_out`, sắp lại thứ tự lựa chọn, xóa mềm nhóm kéo theo ẩn lựa chọn bên trong, truy cập không phải Owner → 403/401 (theo middleware hiện có), theo mẫu `tests/categories.rs` + `tests/categories_reorder.rs`.

## Pha cuối: Polish & Cross-cutting

- [X] T012 Chạy `cd app/be && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test option_groups` và sửa mọi lỗi/cảnh báo phát sinh từ các file trên.
- [X] T013 Chụp/ghi lại bằng chứng kết quả test (output `cargo test option_groups`) vào `.specify/specs/C-09/evidence/` (ví dụ `cargo-test.txt`), kèm đường dẫn file test case `app/be/tests/option_groups.rs` dùng làm bằng chứng.
- [X] T014 Ghi `.specify/specs/C-09/wiki-note.md` (≤ 25 dòng, theo quy ước chế độ `--batch`): đã làm gì, file code chính, quyết định/quy tắc mới (không `branch_id`, xóa mềm nhóm kéo theo options), trang wiki nên cập nhật (ví dụ trang nghiệp vụ menu/tùy chọn, trang mô hình dữ liệu).

## Sơ đồ phụ thuộc

Setup (T001–T002) → Foundational (T003) → User Story 1 (T004–T011, tuần tự theo thứ tự liệt kê vì cùng sửa 1–2 file; T011 có thể viết song song với T004–T010 vì là file test riêng, nhưng cần chạy sau khi các handler đã tồn tại để biên dịch qua) → Polish (T012–T014).

## Ví dụ chạy song song

- T001 và T002 có thể làm song song (2 file migration khác nhau) nhưng không đánh `[P]` vì migration thường áp dụng tuần tự theo tên file; vẫn an toàn làm nối tiếp.
- T011 đánh `[P]` vì là file test riêng (`tests/option_groups.rs`), không đụng file service/handler.

## Chiến lược triển khai

- MVP đề xuất: toàn bộ User Story 1 (chỉ có một story, không chia nhỏ thêm vì hạng mục đã gọn trong 3 giờ ước lượng).
- Thứ tự giao hàng: Setup → Foundational → User Story 1 → Polish, không tách phase giao hàng trung gian.
