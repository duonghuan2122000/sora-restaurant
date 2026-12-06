# Test case C-10 (`app/fe/src/__tests__/option-groups.spec.ts`)

| # | Kịch bản | Kết quả |
|---|---|---|
| 1 | validateGroup: tên rỗng, min > max, số âm bị từ chối | Qua |
| 2 | validateOption: giá âm/lẻ bị từ chối | Qua |
| 3 | describeSelect: "Chọn 1 (bắt buộc)", "Chọn 0–3 (tùy chọn)" | Qua |
| 4 | Hiện nhóm, lựa chọn, giá, nhãn hết hàng | Qua |
| 5 | Danh sách trống báo chưa có nhóm | Qua |
| 6 | Hết hàng, đổi thứ tự (reorder), xóa nhóm gọi đúng API | Qua |

Toàn bộ: build, `test:unit` (293 test), lint đều qua. Ảnh chụp màn hình không chụp được (không có trình duyệt/BE trong môi trường batch); bằng chứng là log test.
