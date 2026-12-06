# Danh sách task: D-02 Màn khu vực

- [X] T001 Viết `app/fe/src/lib/areas.ts` (`Area`, `fetchAreas`, `createArea`, `updateArea`, `reorderAreas`, `deleteArea`, `validateAreaName`, `buildAreaPayload`) theo hợp đồng `.specify/specs/D-01/contracts/areas.md`.
- [X] T002 [P] Viết test `app/fe/src/__tests__/areas.spec.ts` cho các hàm ở T001 (validate, payload, parse danh sách).
- [X] T003 Viết `app/fe/src/components/admin/AreaFormDialog.vue` (thêm/sửa tên khu vực, lỗi theo trường `name`).
- [X] T004 [P] Viết test `app/fe/src/__tests__/area-form.spec.ts` cho `AreaFormDialog.vue` (hợp lệ, lỗi rỗng/quá dài, lỗi 422 từ máy chủ).
- [X] T005 Viết `app/fe/src/views/admin/AreaListView.vue`: tải danh sách theo `auth.currentBranch`, thêm/sửa (mở `AreaFormDialog`), nút lên/xuống gọi `reorderAreas`, xóa có xác nhận (409 `area_not_empty` → thông báo riêng), trạng thái tải/rỗng/lỗi kèm nút thử lại, thông báo khi chưa chọn chi nhánh.
- [X] T006 [P] Viết test `app/fe/src/__tests__/area-view.spec.ts` cho `AreaListView.vue` (danh sách, thêm, sửa, đổi thứ tự, xóa thành công/409, trạng thái rỗng/lỗi, chưa chọn chi nhánh).
- [X] T007 Thêm route `areas` (`admin-areas`, `meta.managementOnly: true`) vào `app/fe/src/router/admin.ts`, trỏ tới `AreaListView.vue`.
- [X] T008 Thêm mục "Khu vực" (`managementOnly: true`) vào `app/fe/src/lib/admin-nav.ts`.
- [X] T009 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`; sửa lỗi phát sinh cho tới khi cả ba qua.
- [X] T010 Chụp bằng chứng: lưu log/kết quả test (`npm run test:unit` qua) và ảnh màn `AreaListView.vue` ở các mốc 390/820/≥1280 px (nếu có cách chụp) vào `.specify/specs/D-02/evidence/`; nếu không chụp được ảnh thực, ghi rõ trong `evidence/README.md` cách đã kiểm tra (ví dụ test responsive bằng CSS review) và log test làm bằng chứng chính.
