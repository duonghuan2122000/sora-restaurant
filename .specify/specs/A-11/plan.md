# Kế hoạch triển khai: Form nhân viên, khóa và đặt lại mật khẩu

**Mã PBI**: A-11 · **Spec**: [spec.md](spec.md) · **Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Chỉ FE `app/fe`: Vue 3 + TS, SCSS BEM `sora-`, Vitest + @vue/test-utils. Không đổi BE. Không có constitution.md → theo `CLAUDE.md`.
- Hợp đồng API (nhóm `web`, gọi bằng `web()`), xem `research.md`:
  - `POST /users` body `{name, email?, phone?, password, role, branches:number[], stations?:[{branch_id, station}]}`.
  - `PATCH /users/{id}` body mọi trường tùy chọn: `name, email, phone, role (chỉ Owner), branches, stations`.
  - `POST /users/{id}/deactivate` · `/activate` (không body) · `POST /users/{id}/password` `{password}`. Thành công trả `StaffMember`.
  - Lỗi 422 `validation_failed` kèm lỗi theo trường (`name, email, phone, password, role, branches, stations`).
- Tái dùng: `useFormErrors`, `FieldError`, `orphans`, `ROLE_LABELS`, `fetchBranches`, store `auth`, `Button`.

## Kiểm tra theo hiến pháp dự án

Không có constitution.md; đối chiếu `CLAUDE.md` gốc và FE: tiếng Việt ✅, SCSS BEM `sora-` ✅, không đụng thanh toán/tenant ✅, phân quyền FE chỉ để tiện dụng ✅.

## Quyết định thiết kế

- Mở rộng `lib/staff.ts`: kiểu `StaffInput`, `STATIONS` + `STATION_LABELS`, `createStaff`, `updateStaff`, `setStaffActive`, `resetStaffPassword`, `validateStaff` (kiểm phía client: tên, ≥ 1 liên hệ, mật khẩu ≥ 8, ≥ 1 chi nhánh, bếp đúng 1 chi nhánh + trạm), `buildStaffPayload` (chỉ gửi `stations` khi vai trò bếp), `canManage(actor, target)` (không phải owner, không phải chính mình; Manager chỉ staff/kitchen).
- Form `components/admin/StaffFormDialog.vue` (tạo/sửa, hộp thoại; ≤ 390 px full màn): chống bấm đúp, lỗi theo trường qua `useFormErrors`, lỗi trường lạ vào thông báo chung. Vai trò/chi nhánh lọc theo phạm vi người thao tác (Manager: Phục vụ/Bếp, chi nhánh của mình, không đổi vai trò khi sửa).
- `components/admin/StaffConfirmDialog.vue` dùng chung cho xác nhận khóa/mở; `components/admin/StaffPasswordDialog.vue` cho đặt lại mật khẩu (nhập + nhập lại).
- `StaffListView.vue`: nút "Thêm nhân viên", menu thao tác mỗi dòng (Sửa / Khóa|Mở khóa / Đặt lại mật khẩu, ẩn theo `canManage`); sau thao tác thành công cập nhật dòng tại chỗ (khóa) hoặc tải lại giữ bộ lọc (tạo/sửa).

## Cấu trúc file

- Mới: `components/admin/StaffFormDialog.vue`, `StaffConfirmDialog.vue`, `StaffPasswordDialog.vue`, `__tests__/staff-form.spec.ts`, `__tests__/staff-actions.spec.ts`.
- Sửa: `lib/staff.ts`, `views/admin/StaffListView.vue`, `__tests__/staff.spec.ts`, `app/fe/CLAUDE.md`, `docs/lo-trinh.md`, wiki.

## Kiểm thử

Vitest: `validateStaff`, `buildStaffPayload`, `canManage`, các hàm gọi API đúng đường dẫn/body; form (hiện lỗi 422 đúng ô, giữ dữ liệu, ô Trạm theo vai trò, Manager bị giới hạn lựa chọn, chống bấm đúp); khóa/mở khóa và đặt lại mật khẩu trong view. Chụp màn hình bằng chứng ở 390/820/1280 px.

## Rủi ro

- Manager không được đụng tài khoản manager khác: dựa `canManage`, máy chủ vẫn là chốt chặn.
- Đổi chi nhánh của bếp phải gửi lại `stations` — payload luôn kèm trạm khi vai trò bếp.
