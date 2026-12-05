# Danh sách Task: Component tải ảnh dùng chung

**Mã PBI**: N-23
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Xác nhận môi trường FE chạy được (`cd app/fe && npm install`, `npm run test:unit -- --run`) và đọc `app/fe/src/lib/api.ts`, `app/fe/src/components/FieldError.vue` để dùng lại

## Pha 2: Foundational

- [X] T002 Tạo `app/fe/src/lib/imageUpload.ts`: kiểu `UploadPurpose`, `UploadedImage`, hằng số giới hạn, `validateImage(file)` trả thông báo tiếng Việt hoặc null

## Pha 3: User Story 1 - Chọn, xem trước, tải lên với tiến độ (Ưu tiên: P1)

**Mục tiêu**: chọn/kéo thả ảnh, xem trước, tiến độ, nhận đường dẫn ảnh.
**Tiêu chí kiểm thử độc lập**: test component với API và XHR giả đi đủ presign → PUT → confirm và phát `update:modelValue`.

- [X] T003 [US1] Thêm `uploadImage(file, purpose, {onProgress, signal})` vào `app/fe/src/lib/imageUpload.ts` (presign qua `web()`, PUT bằng XMLHttpRequest có tiến độ và hủy, confirm)
- [X] T004 [US1] Tạo `app/fe/src/components/ImageUploader.vue`: props/emits, input file ẩn, kéo thả, xem trước, thanh tiến độ, trạng thái, SCSS BEM `sora-image-uploader`, khung theo mục đích (logo/cover/item), hỗ trợ bàn phím và disabled

## Pha 4: User Story 2 - Lỗi, thử lại, xóa/thay ảnh (Ưu tiên: P1)

**Mục tiêu**: báo lỗi rõ, thử lại, xóa, hủy, ảnh có sẵn.

- [X] T005 [US2] Hoàn thiện trong `app/fe/src/components/ImageUploader.vue`: lỗi tại máy và lỗi `ApiError` (FieldError), nút Thử lại/Xóa/Đổi ảnh, hủy lần tải cũ, thu hồi object URL, ảnh có sẵn từ `modelValue`

## Pha 5: Kiểm thử

- [X] T006 [P] Viết `app/fe/src/__tests__/image-upload.spec.ts` (validate, uploadImage: thứ tự gọi, tiến độ, hủy, lỗi 422/mạng)
- [X] T007 [P] Viết `app/fe/src/__tests__/image-uploader.spec.ts` (các kịch bản chấp nhận 1–8 và trường hợp biên của spec)

## Pha cuối: Polish & Cross-cutting

- [X] T008 Chạy `npm run build`, `npm run test:unit -- --run`, `npm run lint` trong `app/fe`; lưu log và file test case làm bằng chứng vào `.specify/specs/N-23/evidence/`
- [X] T009 Ghi chú component dùng chung vào `app/fe/CLAUDE.md` (cách dùng `ImageUploader`)

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → (T006, T007) → T008 → T009.

## Chiến lược triển khai

- MVP: US1 (T001–T004). Sau đó US2, test, kiểm tra tổng.
- Song song: T006 và T007.
