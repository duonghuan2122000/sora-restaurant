# Bằng chứng test: D-05 (Màn bàn + hộp thoại tạo bàn hàng loạt)

Log đầy đủ: `.specify/specs/D-05/evidence/vitest.log`. Toàn bộ suite: 35 file, 256 test, đều pass. `npm run build`, `oxlint`, `eslint` (không `--fix`) đều exit 0.

| Task | Kiểm tra | Input | Expected | Kết quả |
| --- | --- | --- | --- | --- |
| T001/T002 | Sinh dãy tên | prefix `B`, 1–20 | B01…B20, đệm 2 chữ số | PASS |
| T001/T002 | Sinh dãy tên | `T`, 99–100 | T99, T100 | PASS |
| T001/T002 | Validate dãy | dãy hợp lệ | không lỗi | PASS |
| T001/T002 | Validate dãy | tiền tố rỗng / dãy ngược / không phải số / chưa chọn khu vực | lỗi đúng trường | PASS |
| T001/T002 | Validate dãy | 50 bàn / 51 bàn | 50 hợp lệ, 51 bị chặn | PASS |
| T004 | Màn bàn không chọn chi nhánh | — | không gọi API, báo chọn chi nhánh | PASS |
| T004 | Nhóm theo khu vực | 3 bàn, 2 khu vực, 1 bàn tắt | đúng nhóm, nhãn "Tắt" | PASS |
| T004 | Mở hộp thoại và gửi | từ 3 đến 4, khu vực 1 | gọi `bulkCreateTables(2, 1, ['B03','B04'])`, báo "Đã tạo 1 bàn" | PASS |
| T004 | Tên trùng từ API | `errors.names` = B07 | hiện đúng thông báo, giữ tiền tố | PASS |
| T004 | Chống gửi lặp | submit 2 lần khi đang chờ | chỉ 1 lần gọi API | PASS |
| T004 | Chặn dãy vượt giới hạn | đến số 99 | không gọi API, hiện "tối đa 50" | PASS |
| T007 | Route `/admin/tables` | mục Bàn đã có route | mục không còn mờ (điều chỉnh `admin-layout.spec.ts`: 4 → 3 mục mờ) | PASS |

Ghi chú: chưa chụp ảnh màn hình. Giao diện dùng lại mẫu của màn Khu vực và hộp thoại Khu vực; không có điểm cần đối chiếu trực quan riêng trong phạm vi batch.
