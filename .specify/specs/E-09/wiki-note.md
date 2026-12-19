# Ghi chú wiki: E-09

- Đã làm: khung giờ bán riêng theo chi nhánh cho món chung (BE API + FE màn Menu tại chi nhánh).
- BE: migration `2026_12_19_000002_alter_branch_item_overrides_add_hours.rs` thêm `time_from`, `time_to` (nullable) vào `branch_item_overrides`; handler `app/be/src/http/handlers/branch_item_hours.rs` (GET/PUT/DELETE `/branches/{branch}/item-hours[/{item}]`, nhóm MANAGEMENT + `require_branch` + `bump_menu_cache`); `services/effective_menu.rs` dùng `COALESCE(o.time_from, m.time_from)` / `COALESCE(o.time_to, m.time_to)`.
- FE: `app/fe/src/lib/branchMenu.ts` thêm `ItemHours`, `fetchItemHours/setItemHours/resetItemHours/hourMap/validateItemHours`; `app/fe/src/views/admin/BranchMenuView.vue` hiện khung giờ hiệu lực, nhãn "Khung giờ riêng", form hai ô giờ, nút "Trở về khung giờ chung".
- Quy tắc: PUT bắt buộc đủ hai đầu giờ, kiểm bằng `services::categories::clean_window` (HH:MM, khác nhau, bắt đầu > kết thúc là qua nửa đêm); DELETE đặt cả hai cột NULL = dùng khung giờ món chung; audit `branch_item.hours` (DELETE chỉ ghi khi thực sự xóa); món riêng chi nhánh/không tồn tại → 404.
- Nghiệp vụ mục 4.7 docs/nghiep-vu.md đã bổ sung hợp đồng API. Khung giờ hiệu lực tự áp cho menu khách và kiểm tra giỏ (BR-08).
- Wiki nên cập nhật: làn overrides (E), trang menu hiệu lực/BR-08, trang quản trị Menu tại chi nhánh, lộ trình E-09.
