# Kế hoạch triển khai: D-02 Màn khu vực

**Mã PBI**: D-02 · **Chế độ**: gọn (≤ 2 giờ, không còn [CẦN LÀM RÕ])

## File thêm/sửa (`app/fe`)

- `src/lib/areas.ts` (mới): `Area`, `fetchAreas(branchId)`, `createArea`, `updateArea`, `reorderAreas`, `deleteArea`, `validateAreaName` — theo mẫu `lib/categories.ts`/`lib/branches.ts`, gọi `web()` tới `/branches/{branch}/areas...` (hợp đồng D-01: `.specify/specs/D-01/contracts/areas.md`).
- `src/components/admin/AreaFormDialog.vue` (mới): hộp thoại thêm/sửa, một ô tên (≤60), theo mẫu `BranchFormDialog.vue`.
- `src/views/admin/AreaListView.vue` (mới): danh sách theo `sort`, nút lên/xuống đổi thứ tự (gọi `reorderAreas` ngay), sửa, xóa có xác nhận (409 `area_not_empty` → thông báo riêng), trạng thái tải/rỗng/lỗi — theo mẫu `CategoryListView.vue`. Lấy chi nhánh từ `auth.currentBranch` (store `stores/auth.ts`); nếu `null` (owner nhiều chi nhánh chưa chọn) hiện thông báo "Chọn chi nhánh ở thanh trên để xem khu vực" thay vì gọi API.
- `src/router/admin.ts`: thêm route `areas` (`name: admin-areas`, `meta.managementOnly: true`).
- `src/lib/admin-nav.ts`: thêm mục "Khu vực" (`managementOnly: true`, icon `MapPin` hoặc tương tự có sẵn trong `lucide-vue-next`).
- `src/__tests__/areas.spec.ts`, `area-form.spec.ts`, `area-view.spec.ts` (mới, theo mẫu các file `category-*.spec.ts`/`branch-*.spec.ts`).

## Quyết định kỹ thuật chính

- Dùng nút lên/xuống (không kéo thả) để tránh thêm thư viện mới, vẫn gọi đúng API `reorder` — khớp giả định trong spec.md.
- Tái dùng `auth.currentBranch`/`BranchSwitcher` đã có (A-06) thay vì làm lại cơ chế chọn chi nhánh.
- Theo đúng mẫu lỗi/chống bấm nhiều lần/thông báo đã dùng ở C-02 (`ApiError`, `busyId`, `notice`/`problem`).

## Rủi ro / liên quan BR

- Phụ thuộc API D-01 (đã `✅`, hợp đồng ổn định).
- `managementOnly` đã có cơ chế guard (A-10/B-04); chỉ thêm route + nav, không sửa guard.
- Không đụng màn `/admin/tables` (D-03 trở đi).
