# Test case N-16: Layout khách

Kết quả chạy: `test-output.txt` (unit 34/34 qua, lint qua, build qua). Ảnh: `T010-<kích thước>-<sáng|tối>-result.png` (chụp bằng Chrome headless, trang `/m`; biểu tượng Vue devtools ở đáy ảnh là của dev server, không thuộc layout).

| # | Task | Input | Expected | Actual | Kết quả |
|---|------|-------|----------|--------|---------|
| 1 | T008 | Mở `/m`, không subtitle | Hiện "Sora Restaurant", vùng nội dung, không có dòng phụ | Đúng | PASS |
| 2 | T008 | Màn hình con gọi `useCustomerSubtitle('CN1 · Bàn 3')` | Dòng phụ hiện đúng | Đúng | PASS |
| 3 | T008 | Không có CustomerFooter / có CustomerFooter | Thanh dưới ẩn / hiện, chứa nút "Xem giỏ" | Đúng (cần `Teleport defer`; lần chạy đầu FAIL vì đích chưa mount, đã sửa) | PASS |
| 4 | T008 | `/m` qua router thật | Tên `customer-home`, 2 route khớp (layout + con) | Đúng | PASS |
| 5 | T010 | 390x844 sáng/tối | Đầu trang, nội dung, thanh dưới đủ, không cuộn ngang | Xem ảnh | PASS |
| 6 | T010 | 820x1180, 1280x800 sáng/tối | Khung ~420 px căn giữa, bo góc | Xem ảnh | PASS |
| 7 | T009 | build, test:unit, lint | Đều qua | Đều qua | PASS |

Ghi chú: cờ `preferredColorScheme` của Chrome headless đảo nghĩa so với kỳ vọng, đã hoán đổi khi chụp để nhãn sáng/tối khớp ảnh.
