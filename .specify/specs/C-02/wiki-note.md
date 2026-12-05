# Ghi chú wiki — C-02 Màn danh mục

**Đã làm**: màn FE `/admin/menu/categories` cho Owner: danh sách (cả ẩn), thêm/sửa trong hộp thoại, ẩn/hiện nhanh, xóa có xác nhận; dùng API C-01.

**File chính**
- `app/fe/src/lib/categories.ts`, `views/admin/CategoryListView.vue`, `components/admin/CategoryFormDialog.vue`
- `router/admin.ts` (route `ownerOnly`), `lib/admin-nav.ts` (mục "Danh mục")
- Test: `categories.spec.ts`, `category-form.spec.ts`, `category-view.spec.ts`

**Quyết định/quy tắc**
- Chỉ Owner (API C-01 yêu cầu Owner); mục "Thực đơn" `/admin/menu` giữ cho màn món.
- Khung giờ phải đủ cặp từ/đến hoặc trống cả hai (gửi `null`); từ > đến = qua nửa đêm.
- Xóa danh mục còn món → 409 `category_not_empty` → thông báo riêng.
- Kéo thả sắp thứ tự không làm ở đây (C-14); không hiển thị số món (API không trả).

**Trang wiki nên cập nhật**: wiki cong-nghe/fe (màn quản trị), nghiep-vu quản lý thực đơn 4.1, lo-trinh (đánh ✅ C-02).
