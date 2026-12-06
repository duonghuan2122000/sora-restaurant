# Kế hoạch: E-05

- Migration `2026_12_06_000050_alter_branch_item_overrides_add_sold_out.rs`: cột `sold_out` boolean mặc định false.
- Handler `app/be/src/http/handlers/branch_item_sold_out.rs` (index, update), upsert theo mẫu E-01, ghi audit.
- Route trong `app/be/src/routes/web.rs`, nhóm `STAFF_ANY` + `require_branch`.
- Quyết định: cột `sold_out` riêng thay vì `status` nullable như docs ghi trước đó, vì đơn giản và không đụng `enabled`; đã sửa dòng bảng dữ liệu trong docs/nghiep-vu.md.
- Việc dùng `sold_out` ở truy vấn menu hiệu lực thuộc E-10; tự mở bán lại thuộc E-12.
