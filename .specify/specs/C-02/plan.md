# Kế hoạch triển khai: Màn danh mục

**Mã PBI**: C-02
**Liên kết spec**: .specify/specs/C-02/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- TypeScript, Vue 3 (`app/fe`), SCSS BEM tiền tố `sora-`, shadcn-vue `Button`, `useFormErrors`/`FieldError`, `web()` trong `lib/api.ts`.
- Dữ liệu: không có; gọi API C-01: `GET/POST /menu/categories`, `PUT/DELETE /menu/categories/{id}`.
- Kiểm thử: Vitest + @vue/test-utils, mô phỏng thư viện như `branch-*.spec.ts`.
- Không còn `NEEDS CLARIFICATION`.

## Kiểm tra theo hiến pháp dự án

Không có `constitution.md`; đối chiếu `CLAUDE.md`: tiếng Việt, SCSS BEM `sora-`, form dùng `useFormErrors`, không đụng quyết định đã chốt — đạt.

## Giai đoạn 0 — Nghiên cứu

- Hợp đồng C-01: đối tượng `{id,name,sort,visible,time_from,time_to}`; PUT chỉ đổi trường có mặt, `null` ở khung giờ = xóa; 409 `category_not_empty`; 422 theo `name`, `time_from`, `time_to`; 204 khi xóa.
- Quyền: API chỉ Owner → route `meta.ownerOnly` (guard sẵn có), nav `ownerOnly`.
- `web()` cần xử lý được 204 (kiểm tra `lib/api.ts`).

## Giai đoạn 1 — Thiết kế

Không đổi mô hình dữ liệu/hợp đồng; không tạo `contracts/`.

## Cấu trúc dự kiến

- `app/fe/src/lib/categories.ts` (mới): kiểu, `fetchCategories`, `createCategory`, `updateCategory`, `deleteCategory`, `setCategoryVisible`, `validateCategory`, `buildCategoryPayload`, `formatTimeRange`.
- `app/fe/src/views/admin/CategoryListView.vue` (mới): danh sách, ẩn/hiện, xóa có xác nhận, trạng thái tải/rỗng/lỗi.
- `app/fe/src/components/admin/CategoryFormDialog.vue` (mới): form tên + khung giờ + hiển thị.
- `app/fe/src/router/admin.ts`, `app/fe/src/lib/admin-nav.ts`: route `menu/categories` (`ownerOnly`) và mục "Danh mục".
- Test: `categories.spec.ts`, `category-form.spec.ts`, `category-view.spec.ts`.
- `app/fe/CLAUDE.md` thêm mục "Màn danh mục (C-02)"; `docs/nghiep-vu.md` 4.1 thêm 1 dòng.

## Rủi ro

- Xóa danh mục còn món chỉ biết qua 409 (C-03 đã nối món thật).
- Test `admin-layout.spec` đếm mục nav mờ; mục mới có route nên số mờ không đổi (kiểm lại).
