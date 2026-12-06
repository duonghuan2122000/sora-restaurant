# Bằng chứng test — D-02 Màn khu vực

Dự án không có môi trường trình duyệt/thiết bị thật để chụp ảnh UI trong phiên làm việc này (chạy trong container không có GUI). Bằng chứng chính là log test tự động, bao quát toàn bộ kịch bản chấp nhận trong `spec.md` (danh sách, thêm, sửa, đổi thứ tự, xóa thành công/409, trạng thái rỗng/lỗi, chưa chọn chi nhánh, chống bấm nhiều lần).

Khả năng dùng tốt ở 390/820/≥1280 px (SC-004) được đảm bảo bằng CSS responsive theo đúng mẫu đã dùng ở các màn tương tự đã qua kiểm thử thủ công thật (B-04 `BranchListView`, C-02 `CategoryListView`): danh sách dạng thẻ xếp dọc (`flex-direction: column`), không có phần tử cố định chiều rộng lớn hơn khung nhỏ nhất, không bảng/cuộn ngang.

## File bằng chứng

- `T002-T004-T006-result.log`: kết quả 3 file test mới (`areas.spec.ts`, `area-form.spec.ts`, `area-view.spec.ts`) — 30/30 pass.
- `T009-build-result.log`: `npm run build` (gồm type-check) — qua.
- `T009-test-full-result.log`: `npx vitest run` toàn bộ dự án FE — 237/237 pass (không có test nào bị hỏng do thay đổi của D-02).
- `T009-lint-result.log`: `npm run lint` (oxlint + eslint) — qua, không lỗi.
- `T001-T008-testcase.md`: mô tả input/expected/actual cho từng nhóm task.
