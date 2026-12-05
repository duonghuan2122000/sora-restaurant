# Danh sách Task: Đọc lỗi API và hiện lỗi theo trường

**Mã PBI**: N-13
**Nguồn**: plan.md, spec.md, research.md, quickstart.md; hợp đồng `.specify/specs/N-12/contracts/error-response.md`

## Pha 1: Setup

- [X] T001 Xác nhận baseline: chạy `npm run test:unit` trong `app/fe` để biết test hiện có (auth.spec.ts) đang qua

## Pha 2: Foundational

- [X] T002 Mở rộng `ApiError` trong `app/fe/src/lib/api.ts`: thêm `code`, `errors` (tham số tùy chọn thứ 3), giữ nguyên `status`/`message`

## Pha 3: User Story 1 - Đọc lỗi theo quy ước (Ưu tiên: P1)

**Mục tiêu**: `api()`/`web()` ném `ApiError` có mã, thông báo tiếng Việt, lỗi theo trường; sai quy ước/mất mạng vẫn ra thông báo tiếng Việt.
**Tiêu chí kiểm thử độc lập**: test unit `api-error.spec.ts` qua.

- [X] T003 [US1] Thêm `parseApiError` và bảng thông báo tiếng Việt theo trạng thái vào `app/fe/src/lib/api.ts`; `request` dùng nó khi `!response.ok` và bắt lỗi mạng (status 0, `network_error`)
- [X] T004 [P] [US1] Viết test unit `app/fe/src/__tests__/api-error.spec.ts` (validation_failed + errors lồng, code/message tùy chỉnh, JSON sai quy ước, body rỗng, mất kết nối, 401 cũ vẫn qua)

## Pha 4: User Story 2 - Hiện lỗi theo trường trên form (Ưu tiên: P2)

**Mục tiêu**: composable + component dùng chung.
**Tiêu chí kiểm thử độc lập**: test `form-errors.spec.ts` qua.

- [X] T005 [US2] Tạo `app/fe/src/lib/formErrors.ts` (`useFormErrors`: `setFromError`, `clear`, `clearField`, `first`, `all`, `message`, `orphans`)
- [X] T006 [P] [US2] Tạo `app/fe/src/components/FieldError.vue` (SCSS BEM `sora-field-error`, `role="alert"`)
- [X] T007 [P] [US2] Viết test `app/fe/src/__tests__/form-errors.spec.ts` (gắn lỗi theo trường, xóa theo trường, xóa tất cả, lỗi không phải ApiError, orphans, render FieldError)

## Pha cuối: Polish & Cross-cutting

- [X] T008 Thêm mục "Xử lý lỗi API" ngắn vào `app/fe/CLAUDE.md`
- [X] T009 Chạy `npm run build`, `npm run test:unit`, `npm run lint`, `npm run format`; lưu kết quả vào `.specify/specs/N-13/evidence/`

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004; T002 → T005 → T007; T006 độc lập; T009 cuối.

## Chiến lược triển khai

- MVP: User Story 1 (T002–T004) — đáp ứng tiêu chí xong "test unit cho phần đọc lỗi".
- Tiếp theo: User Story 2, rồi Polish.
