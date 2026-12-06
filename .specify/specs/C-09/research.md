# Nghiên cứu kỹ thuật: C-09

Không có điểm `NEEDS CLARIFICATION` trong Ngữ cảnh kỹ thuật — tái dùng nguyên vẹn khuôn mẫu đã có ở hạng mục C-01 (`categories`).

- **Quyết định**: Mô hình 2 bảng `option_groups` (nhóm) và `options` (lựa chọn, FK `group_id`), xóa mềm bằng `deleted_at` ở cả hai bảng, giống `categories`/`menu_items`.
  - **Lý do**: Đúng theo thiết kế dữ liệu đã chốt ở mục 9 `docs/nghiep-vu.md` (`option_groups`, `options`); nhất quán với cách `categories` xóa mềm và không có cột tenant.
  - **Phương án khác đã xem xét**: Gộp 1 bảng JSON lựa chọn trong `option_groups` — bị loại vì khó đánh sold_out/sort từng lựa chọn và không khớp bảng thiết kế sẵn trong docs.

- **Quyết định**: API gồm `menu/option-groups` (CRUD nhóm) và `menu/option-groups/{group}/options` (CRUD lựa chọn trong nhóm), đặt route trong `src/routes/web.rs` nhóm `require_roles(OWNER)` cạnh `menu/categories`.
  - **Lý do**: Routes hiện tại của làn C nằm ở `web.rs` (không phải `src/routes/api/menu.rs` như AGENTS.md mô tả lý thuyết — khớp với cách `categories`/`menu_items` đã làm thật trong code).
  - **Phương án khác đã xem xét**: Thêm vào `src/routes/api/menu.rs::routes()` (hiện đang rỗng) — không theo vì lệch với nơi các route Owner-only khác của làn C thực sự đăng ký, sẽ gây khó tìm và không nhất quán.

- **Quyết định**: Không thêm cột `branch_id`/tenant vào `option_groups`/`options` — đúng theo quyết định "Không multi-tenant" và theo thiết kế bảng ở `docs/nghiep-vu.md` mục 9 (không có `branch_id`).
  - **Lý do**: Nhóm tùy chọn là dữ liệu dùng chung; hết tùy chọn theo chi nhánh đã có bảng riêng `branch_option_overrides` (E-07, ngoài phạm vi).
  - **Phương án khác đã xem xét**: Không có — đã chốt trong CLAUDE.md và docs.
