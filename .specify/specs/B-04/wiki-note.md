# Ghi chú wiki — B-04 Màn danh sách + form chi nhánh

**Đã làm**: màn FE `/admin/branches` (Owner/Manager xem danh sách; chỉ Owner thêm/sửa qua hộp thoại), dùng API B-03.

**File code chính**
- `app/fe/src/lib/branches.ts` (API, validate, payload)
- `app/fe/src/views/admin/BranchListView.vue`
- `app/fe/src/components/admin/BranchFormDialog.vue`
- `app/fe/src/router/admin.ts`, `app/fe/src/lib/admin-nav.ts` (cờ `managementOnly`)
- Test: `branches.spec.ts`, `branch-view.spec.ts`, `branch-form.spec.ts`; sửa `admin-layout.spec.ts` (4 mục mờ)

**Quyết định/quy tắc**
- Form là hộp thoại, không route riêng (giống A-11); Manager chỉ xem.
- Validate FE khớp B-03; ô trống gửi `null`; danh sách không phân trang/lọc, sắp theo tên.
- Không đụng `fetchBranches` của A-10.

**Trang wiki nên cập nhật**: trang FE quản trị/thương hiệu-chi nhánh trong `wiki/nghiep-vu/` và `wiki/cong-nghe/`, lộ trình (B-04 xong, 182 test FE qua).
