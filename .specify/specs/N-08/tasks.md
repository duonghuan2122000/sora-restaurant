# Danh sách Task: Lưu trữ thương hiệu và chi nhánh

**Mã PBI**: N-08
**Nguồn**: plan.md, spec.md, data-model.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Xác nhận môi trường test đã sẵn (`.env.testing`, DB `sora_restaurant_test`, `GRANT ALL ON *.* TO 'sora'@'%'` theo `app/be/CLAUDE.md`) — không tạo file mới nếu đã có.

## Pha 2: Foundational

*(Không có — hạng mục này không có bảng/phụ thuộc nền tảng nào khác ngoài các migration ở Pha 3)*

## Pha 3: User Story 1 - Tạo bảng `brand_settings` và `branches` (Ưu tiên: P1)

**Mục tiêu**: Có nơi lưu thông tin thương hiệu (1 bản ghi) và chi nhánh đúng cột theo `docs/nghiep-vu.md` mục 8, với các ràng buộc mặc định theo FR-003…FR-007.

**Tiêu chí kiểm thử độc lập**: Chạy `cargo run -- migrate` trên DB sạch, đối chiếu cột hai bảng với `data-model.md`; `cargo test` qua.

- [X] T002 [US1] Tạo migration `app/be/database/migrations/2026_12_05_000003_create_brand_settings_table.rs`: bảng `brand_settings` (`id`, `name` nullable, `logo_url` nullable, `cover_url` nullable, `brand_color` nullable, `timestamps()`), theo `data-model.md`.
- [X] T003 [US1] Tạo migration `app/be/database/migrations/2026_12_05_000004_create_branches_table.rs`: bảng `branches` (`id`, `code` string unique, `name` string, `address` nullable, `phone` nullable, `opening_hours` json nullable, `holidays` json nullable, `ordering_enabled` boolean default `true`, `auto_confirm` boolean default `false`, `status` enumeration(`active`,`paused`,`closed`) default `active`, `timestamps()`), theo `data-model.md`. Phải đứng sau T002 về thứ tự timestamp file (không phụ thuộc kỹ thuật, chỉ để tránh trùng tên khi build).
- [X] T004 [US1] Viết feature test `app/be/tests/brand_settings_and_branches.rs`: kiểm tra (a) migrate xong có đủ 2 bảng và đúng cột; (b) chèn chi nhánh chỉ với `code`+`name` → đọc lại `auto_confirm=false`, `ordering_enabled=true`, `status='active'` (SC-002); (c) chèn trùng `code` → bị từ chối (SC-003); (d) chèn `opening_hours`/`holidays` dạng JSON tuỳ ý → đọc lại giữ nguyên.
- [X] T005 [US1] Chạy `cargo run -- migrate:rollback` rồi `cargo run -- migrate` lại trên DB dev cục bộ để xác nhận FR-006 (hoàn tác/chạy lại không lỗi); ghi kết quả vào `.specify/specs/N-08/evidence/`.

## Pha cuối: Polish & Cross-cutting

- [X] T006 `cargo fmt --check` và `cargo clippy --all-targets` qua trên 2 migration + test mới.
- [X] T007 `cargo test` toàn bộ (không chỉ test mới) qua trên DB test; lưu log làm bằng chứng vào `.specify/specs/N-08/evidence/`.
- [X] T008 Cập nhật `wiki/` (qua skill `sora-wiki`) và `docs/lo-trinh.md` (đổi `🚧 N-08` → `✅ N-08`, tick checklist mục 10) sau khi T001–T007 đều qua.

## Sơ đồ phụ thuộc

- T001 không chặn T002/T003 (chỉ xác nhận môi trường), nhưng phải xong trước T004/T005/T007 (cần DB test chạy được).
- T002 → T003 (thứ tự file, không bắt buộc kỹ thuật) → T004 → T005.
- T006, T007 sau khi T002–T005 xong.
- T008 là bước cuối, sau khi T006–T007 đều qua.

## Ví dụ chạy song song

- T002 và T003 có thể viết song song (file khác nhau, không phụ thuộc lẫn nhau về nội dung), nhưng nên giữ thứ tự timestamp tăng dần khi đặt tên file.

## Chiến lược triển khai

- MVP đề xuất: toàn bộ User Story 1 (hạng mục chỉ có một story, không chia nhỏ thêm vì đã nằm trong ước lượng 2 giờ của `docs/lo-trinh.md`).
- Thứ tự giao hàng: T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008.
