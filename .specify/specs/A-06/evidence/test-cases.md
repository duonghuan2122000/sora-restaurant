# Test case: A-06 — Chọn chi nhánh làm việc

Chạy: `cd app/fe && npx vitest run` → 16 file, 106 test PASS (log: `test-output.txt`). `npm run build` và `npm run lint` PASS. Ảnh: `chon-chi-nhanh-{390,820,1280}-result.png` (màn `/chon-chi-nhanh` với máy chủ giả trả người dùng 3 chi nhánh, không cuộn ngang).

| # | File (`src/__tests__/branch.spec.ts`) | Đầu vào | Kỳ vọng | Kết quả |
|---|---|---|---|---|
| 1 | một chi nhánh | staff, 1 chi nhánh | tự chọn, `needsBranch=false` | PASS |
| 2 | nhiều chi nhánh | manager 2 chi nhánh, chọn 2, tạo lại store | cần chọn; sau chọn giữ khi tải lại | PASS |
| 3 | id lạ / không còn được giao | chọn id 99; đổi danh sách | bỏ qua / bỏ lựa chọn cũ | PASS |
| 4 | clear | `clear()` | xóa `branchId` và sessionStorage | PASS |
| 5 | owner | owner không chi nhánh | không bị bắt buộc | PASS |
| 6 | guard | mở `/admin` chưa chọn | chuyển `/chon-chi-nhanh?redirect=/admin`; chọn xong vào được | PASS |
| 7 | không có chi nhánh | staff `branches=[]` | ở màn chọn, thấy thông báo | PASS |
| 8 | màn chọn | bấm chi nhánh thứ 2 | lưu và về `/admin` | PASS |
| 9 | thanh trên | 2 chi nhánh / 1 chi nhánh | đổi được bằng select / chỉ hiện tên | PASS |
| 10 | kds-layout.spec.ts | mount có Pinia | vẫn PASS | PASS |
