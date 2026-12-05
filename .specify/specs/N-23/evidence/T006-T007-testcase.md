# Test case N-23 (T006, T007, T008)

Kết quả: PASS. Log: `T006-T007-result.log` (17 test mới), `T008-test-all.log` (toàn bộ), `T008-build.log`, `T008-lint.log`. Không có ảnh chụp: component chưa gắn vào màn hình nào (B-02/C-08), kiểm bằng test jsdom.

| # | Input | Expected | Actual |
|---|-------|----------|--------|
| 1 | JPG/PNG/WebP ≤ 5 MB | `validateImage` null | PASS |
| 2 | GIF / PDF / 0 byte / 5 242 881 B | Thông báo tiếng Việt | PASS |
| 3 | `uploadImage` hợp lệ | presign → PUT (header từ presign) → confirm; tiến độ 50, 100 | PASS |
| 4 | presign 422 | ApiError 422, không PUT | PASS |
| 5 | kho từ chối PUT 403 | ApiError `upload_failed` | PASS |
| 6 | hủy bằng AbortSignal | UploadAbortedError | PASS |
| 7 | Chọn ảnh hợp lệ (component) | xem trước, progressbar, emit `update:modelValue`+`uploaded` | PASS |
| 8 | File sai loại / quá 5 MB | báo lỗi, không gọi tải lên | PASS |
| 9 | Lỗi 422 từ máy chủ → Thử lại | hiện lỗi theo trường; thử lại thành công | PASS |
| 10 | Xóa ảnh có sẵn / Hủy khi đang tải | emit null; hủy tín hiệu | PASS |
| 11 | Chọn ảnh mới khi đang tải | hủy lần cũ | PASS |
| 12 | disabled; kéo thả nhiều file; modifier theo mục đích; phím Enter | đúng như spec | PASS |
| 13 | `npm run build`, `npm run lint`, `npx vitest run` | exit 0 (13 file, 73+ test) | PASS |
