# Test case B-04 (kết quả: PASS, xem unit-test-result.log, build-result.log, lint-result.log)

| Test | Input | Expected | Actual |
|---|---|---|---|
| branches.spec: validateBranch | mã `Sora Q1`, `sora/q1`, `-sora`, `ab`; tên/địa chỉ quá dài; SĐT `12ab` | lỗi đúng trường | PASS |
| branches.spec: buildBranchPayload/API | ô trống; create/update | `null`; POST `/branches`, PUT `/branches/{id}` | PASS |
| branch-view.spec | Owner/Manager, rỗng, lỗi tải | Owner có Thêm/Sửa, Manager không; trạng thái rỗng, lỗi + thử lại | PASS |
| branch-view.spec | Thêm xong | đóng hộp thoại, thông báo, tải lại | PASS |
| branch-form.spec | thiếu ô, mã sai dạng, 422, 403, bấm đôi, sửa | lỗi dưới ô, giữ dữ liệu, một yêu cầu, nạp sẵn | PASS |
| admin-layout.spec (cập nhật) | mục "Chi nhánh" nay có route | 4 mục mờ thay vì 5 | PASS |

Tổng: 25 file, 182 test qua; `npm run build` và `npm run lint` qua. Không chụp ảnh UI (không chạy app/BE trong môi trường này); bằng chứng dạng log.
