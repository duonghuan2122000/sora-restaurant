# Kế hoạch triển khai: Màn danh sách nhân viên

**Mã PBI**: A-10 · **Spec**: [spec.md](spec.md) · **Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Chỉ FE `app/fe`: Vue 3 + TS, SCSS BEM `sora-`, Vitest + @vue/test-utils. Không đổi BE. Không có constitution.md → theo CLAUDE.md.
- Hợp đồng A-07 (nhóm `web`, session): `GET /users?role&branch&active&q&page&per_page` → `{data, page, per_page, total}`; nhân viên `{id,name,email,phone,role,active,branches:[{id,code,name,station}]}`. Hợp đồng B-03: `GET /branches` (nhóm web; Owner tất cả, Manager chi nhánh được giao) để đổ ô lọc chi nhánh. Cả hai gọi bằng `web()` (không có tiền tố `/api`).
- Tái dùng: `AdminLayout`, `adminNav`, `Button`, store `auth`, `ApiError`/`useFormErrors` (lấy thông báo lỗi).

## Quyết định thiết kế

- Lib `src/lib/staff.ts`: kiểu `StaffMember`, `StaffPage`, `StaffFilters`; `ROLE_LABELS`; `buildStaffQuery(filters)` (bỏ tham số rỗng); `fetchStaff(filters)`; `fetchBranches()`.
- View `src/views/admin/StaffListView.vue`: thanh lọc (vai trò, chi nhánh, trạng thái, ô tìm có debounce 300 ms); danh sách dạng thẻ trên điện thoại, lưới cột từ 768 px; phân trang Trước/Sau; trạng thái tải/rỗng/lỗi + Thử lại; chống kết quả cũ ghi đè (số thứ tự yêu cầu).
- Route `/admin/staff` (name `admin-staff`, `meta.managementOnly`); guard mở rộng: vai trò không phải owner/manager → `/admin`. `adminNav` thêm cờ `managementOnly` cho mục "Nhân viên"; `AdminLayout` lọc theo cờ.

## Cấu trúc file

- Mới: `lib/staff.ts`, `views/admin/StaffListView.vue`, `__tests__/staff.spec.ts`, `__tests__/staff-view.spec.ts`.
- Sửa: `router/admin.ts`, `router/guard.ts`, `lib/admin-nav.ts`, `components/admin/AdminLayout.vue`, `app/fe/CLAUDE.md`, `docs/nghiep-vu.md`, `docs/lo-trinh.md`, wiki.

## Kiểm thử

Vitest: `buildStaffQuery`, `fetchStaff`/`fetchBranches` gọi đúng đường dẫn; view (hiện danh sách, lọc vai trò/chi nhánh/trạng thái gửi đúng tham số, debounce tìm kiếm, phân trang, rỗng, lỗi + thử lại); guard/nav theo vai trò.

## Rủi ro

- Yêu cầu lọc dồn dập: xử lý bằng số thứ tự yêu cầu.
