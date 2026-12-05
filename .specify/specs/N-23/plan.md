# Kế hoạch triển khai: Component tải ảnh dùng chung

**Mã PBI**: N-23 · **Spec**: [spec.md](spec.md) · **Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Chỉ FE `app/fe`: Vue 3 + TypeScript, SCSS BEM tiền tố `sora-`, Vitest + @vue/test-utils (jsdom). Không đổi BE.
- Dùng hợp đồng N-21 (nhóm route `web`, cần session): `POST /uploads/presign` `{purpose, content_type, size}` → `{key, upload:{url,method,headers}, expires_in, max_size}`; `POST /uploads/confirm` `{key}` → `{path, url, content_type, size}`. Gọi qua `web()` trong `src/lib/api.ts`; lỗi là `ApiError` (`errors` theo trường).
- Tiến độ tải: `fetch` không báo tiến độ upload → dùng `XMLHttpRequest` (`upload.onprogress`) cho bước PUT lên URL tạm, có `abort()`.
- Không có constitution.md → bỏ qua Constitution Check; tuân CLAUDE.md (tiếng Việt, mobile-first, BEM `sora-`, lỗi dùng `FieldError`).

## Giai đoạn 0/1 — Quyết định

- Tách logic khỏi giao diện: `src/lib/imageUpload.ts` gồm `validateImage(file)` (JPG/PNG/WebP, 1..5 242 880 B → thông báo tiếng Việt), `uploadImage(file, purpose, {onProgress, signal})` thực hiện presign → PUT (XHR) → confirm, trả `UploadedImage {path, url, contentType, size}`; hủy bằng `AbortSignal`.
- Component `src/components/ImageUploader.vue`:
  - Props: `purpose: 'logo'|'cover'|'item'`, `modelValue?: string|null` (URL ảnh hiện có), `disabled?`, `label?`.
  - Emits: `update:modelValue` (URL công khai, `null` khi xóa), `uploaded` (đối tượng `UploadedImage`).
  - Trạng thái: `idle | uploading | done | error`; xem trước bằng `URL.createObjectURL` (thu hồi khi đổi/unmount); thanh tiến độ `role=progressbar`; lỗi dùng `<FieldError>`; nút Thử lại / Xóa / Đổi ảnh.
  - Khung xem trước theo mục đích qua modifier BEM: logo vuông 1:1, ảnh bìa 16:9 (hoặc 3:1), ảnh món 4:3 (`sora-image-uploader--logo|cover|item`).
  - Bấm hoặc Enter/Space mở hộp chọn file (`<input type=file accept=…>` ẩn), kéo thả (lấy file đầu); chọn mới khi đang tải → hủy lần cũ.
- Không tạo trang riêng; B-02/C-08 sẽ nhúng. (Có thể thêm vào một màn demo? Không — ngoài phạm vi; kiểm chứng bằng test + chụp ảnh component render.)

## Cấu trúc file

- Mới: `app/fe/src/lib/imageUpload.ts`, `app/fe/src/components/ImageUploader.vue`, `app/fe/src/__tests__/image-upload.spec.ts`, `app/fe/src/__tests__/image-uploader.spec.ts`.
- Cập nhật `app/fe/CLAUDE.md` (mục component dùng chung) và `docs/lo-trinh.md`.

## Kiểm thử

Vitest: validate (đúng/sai loại/quá cỡ/0 byte); `uploadImage` với `web` và XHR giả (thứ tự presign→PUT→confirm, tiến độ, hủy, lỗi 422/mạng); component (chọn file → xem trước → tiến độ → emit; file sai → lỗi không gọi API; lỗi → thử lại; xóa; disabled; ảnh có sẵn; modifier theo mục đích). Chụp ảnh bằng bằng chứng render thực tế nếu có trình duyệt.

## Rủi ro

- CORS bucket cho PUT từ trình duyệt thuộc hạ tầng (N-02), ngoài phạm vi; test dùng XHR giả.
