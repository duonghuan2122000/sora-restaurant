# Test case C-02 (kết quả: PASS; xem unit-test-result.log, build-result.log, lint-result.log)

| Test | Input | Expected | Actual |
|---|---|---|---|
| categories.spec: validateCategory | tên rỗng/61 ký tự; giờ thiếu cặp, sai dạng; qua nửa đêm | lỗi đúng trường; qua nửa đêm hợp lệ | PASS |
| categories.spec: payload/format/API | giờ trống; 22:00–02:00 | `null`; nhãn "qua nửa đêm"; đúng method/đường dẫn | PASS |
| category-form.spec | tên rỗng, thiếu giờ, 422, bấm đôi, sửa | lỗi dưới ô, giữ dữ liệu, một yêu cầu, nạp sẵn | PASS |
| category-view.spec | danh sách, rỗng, lỗi tải, ẩn/hiện, thêm, xóa, 409 | đúng hiển thị, thông báo, giữ/bỏ dòng | PASS |
| admin-layout.spec | mục nav mới có route | số mục mờ không đổi | PASS |

Tổng: 28 file, 201 test qua; build và lint qua. Không chụp ảnh UI (không chạy app/BE trong môi trường này); bằng chứng dạng log.
