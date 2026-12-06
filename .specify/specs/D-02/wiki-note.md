# Ghi chú wiki — D-02 Màn khu vực

- Đã làm: màn quản trị FE để Owner/Manager xem/thêm/sửa/sắp thứ tự (nút lên/xuống)/xóa khu vực của chi nhánh đang chọn (`auth.currentBranch`), dùng API khu vực đã có ở D-01.
- File code chính:
  - `app/fe/src/lib/areas.ts` — gọi API `/branches/{branch}/areas...` (D-01).
  - `app/fe/src/components/admin/AreaFormDialog.vue` — hộp thoại thêm/sửa tên khu vực.
  - `app/fe/src/views/admin/AreaListView.vue` — danh sách, sắp thứ tự, xóa (409 `area_not_empty`).
  - `app/fe/src/router/admin.ts` (route `admin-areas`, path `/admin/areas`), `app/fe/src/lib/admin-nav.ts` (mục "Khu vực", `managementOnly`).
- Quyết định/quy tắc mới (tự chọn, không cần hỏi lại):
  - Dùng nút lên/xuống để đổi thứ tự (không kéo thả) — tránh thêm thư viện mới, vẫn gọi đúng API `reorder`.
  - Tái dùng `auth.currentBranch`/`BranchSwitcher` (A-06) để chọn chi nhánh; khi chưa chọn (owner nhiều chi nhánh) hiện thông báo yêu cầu chọn ở thanh trên.
- Trang wiki nên cập nhật: trang mô tả làn D (Khu vực & bàn) nếu có, và trang tổng hợp màn quản trị FE (nếu có liệt kê theo B-04/C-02) — thêm D-02 vào danh sách màn đã có, cùng mẫu dùng lại (`CategoryListView`/`BranchListView`).
