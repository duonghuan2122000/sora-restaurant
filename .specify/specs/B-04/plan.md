# Kế hoạch triển khai: Màn danh sách + form chi nhánh

**Mã PBI**: B-04
**Liên kết spec**: .specify/specs/B-04/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3 (`app/fe`), SCSS BEM tiền tố `sora-`.
- Thư viện: vue-router, Pinia (`stores/auth`), shadcn-vue `Button`, `useFormErrors`/`FieldError`, `web()` trong `lib/api.ts`.
- Lưu trữ dữ liệu: không (gọi API B-03 qua `web()`: `GET /branches`, `POST /branches`, `PUT /branches/{id}`).
- Kiểm thử: Vitest + @vue/test-utils, mô phỏng `web()` theo cách `staff-*.spec.ts` đang làm.
- Ràng buộc: mobile-first 390/820/1280 px, sáng/tối.
- Không còn `NEEDS CLARIFICATION`.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md`: tiếng Việt, SCSS BEM `sora-`, form dùng `useFormErrors`, không đụng quyết định đã chốt — ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

- Hợp đồng B-03: `Branch` = `{id, code, name, address, phone, status, ordering_enabled, auto_confirm}`; `GET /branches` trả mảng; `POST` trả 201, `PUT` thay `code,name,address,phone`; lỗi 422 theo trường (`code`, `name`, `address`, `phone`).
- Mẫu tái dùng: A-10/A-11 (`StaffListView`, `StaffFormDialog`, `lib/staff.ts`) — hộp thoại trên màn danh sách, không route riêng.
- Route `/admin/branches` dùng `meta.managementOnly` (đã có guard cho owner/manager); nút thêm/sửa chỉ hiện khi `auth.user.role === 'owner'`.
- Mục nav "Chi nhánh" đã có trong `admin-nav.ts` nhưng chưa có cờ `managementOnly` → thêm cờ.

## Giai đoạn 1 — Thiết kế

- Không có thay đổi mô hình dữ liệu hay hợp đồng mới; không tạo `contracts/`, `data-model.md`.

## Cấu trúc dự án dự kiến

- `app/fe/src/lib/branches.ts` (mới): kiểu `Branch`, `fetchBranchList`, `createBranch`, `updateBranch`, `validateBranch`, `buildBranchPayload` (chuỗi rỗng → `null`), `STATUS_LABELS`.
- `app/fe/src/views/admin/BranchListView.vue` (mới): danh sách (bảng ≥768 px, thẻ ở mobile), trạng thái tải/rỗng/lỗi + thử lại, nút Thêm/Sửa cho owner.
- `app/fe/src/components/admin/BranchFormDialog.vue` (mới): form mã/tên/địa chỉ/SĐT, lỗi theo trường, chống bấm đôi.
- `app/fe/src/router/admin.ts`: thêm route `branches` (`managementOnly`).
- `app/fe/src/lib/admin-nav.ts`: thêm `managementOnly` cho "Chi nhánh".
- `app/fe/src/__tests__/branches.spec.ts`, `branch-form.spec.ts`, `branch-view.spec.ts` (mới).
- `app/fe/CLAUDE.md`: thêm mục "Màn chi nhánh (B-04)" ngắn; `docs/nghiep-vu.md` mục 4.6 thêm 1 dòng về màn `/admin/branches`.

## Rủi ro & ngoại lệ có lý do

- `GET /branches` hiện cũng dùng cho ô lọc ở A-10 (`fetchBranches`); không đổi hàm đó, `lib/branches.ts` có hàm riêng trả đủ trường.
- Đổi mã chi nhánh khi sửa được B-03 cho phép; form chú thích mã dùng trong đường dẫn.
