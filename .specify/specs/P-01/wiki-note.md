# Wiki note — P-01

**Đã làm**: Migration nền cho quy trình duyệt món riêng chi nhánh (làn P). Thêm cột
`approval_status` (string, default `approved`) vào `menu_items`; tạo bảng `item_approvals`
(`item_id`, `proposed` JSON/text, `submitted_by`, `submitted_at`, `decision`, `decided_by`,
`decided_at`, `reject_reason`, `timestamps`). Không có API/UI — chỉ migration + 1 test tích hợp.

**File code chính**:
- `app/be/database/migrations/2026_12_07_000001_alter_menu_items_add_approval_status.rs`
- `app/be/database/migrations/2026_12_07_000002_create_item_approvals_table.rs`
- `app/be/tests/item_approvals_migration.rs`

**Quyết định/quy tắc mới**:
- `approval_status` mặc định `approved` khi thêm cột (không phá menu hiện có); món riêng mới sẽ
  set `draft` ở tầng ứng dụng (P-02), không phải mặc định cột CSDL.
- `item_approvals.decision`/`reject_reason` không ràng buộc ở CSDL (bắt buộc lý do khi từ chối
  sẽ validate ở tầng ứng dụng khi làm API duyệt).
- `proposed` lưu dạng text/JSON, không tách cột riêng từng trường đề xuất.

**Trang wiki nên cập nhật** (khi chạy `sora-wiki` tổng hợp):
- `nghiep-vu/*` liên quan món riêng chi nhánh & duyệt (mục 4.7) — ghi chú đã có migration nền.
- `cong-nghe/*` mô hình dữ liệu — thêm `item_approvals`, cột `approval_status` của `menu_items`.
- `lo-trinh/*` — P-01 hoàn tất, P-02 (API Manager tạo/sửa món riêng, gửi duyệt) đủ điều kiện làm tiếp.
