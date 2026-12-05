# Test case A-11 — Form nhân viên, khóa, đặt lại mật khẩu

Kết quả: **PASS** — `npx vitest run`: 22 file, 157 test qua (log: `vitest-result.log`); `npm run build`, `npm run lint` qua.

| Task | Input | Kỳ vọng | Thực tế |
|---|---|---|---|
| T003 | `validateStaff` thiếu tên/liên hệ/chi nhánh, mật khẩu ngắn | lỗi theo đúng trường | PASS |
| T003 | `buildStaffPayload` bếp / không phải bếp / Manager sửa | chỉ gửi `stations` khi bếp; Manager không gửi `role` | PASS |
| T003 | `canManage` | Owner/chính mình bị chặn; Manager chỉ staff/kitchen | PASS |
| T003 | `createStaff/updateStaff/setStaffActive/resetStaffPassword` | đúng đường dẫn + phương thức + body | PASS |
| T006 | Gửi form thiếu ô | lỗi dưới đúng ô, không gọi máy chủ | PASS |
| T006 | Máy chủ trả 422 `email` | lỗi hiện dưới ô Email, giữ dữ liệu | PASS |
| T006 | Bấm lưu 2 lần | chỉ 1 yêu cầu | PASS |
| T006 | Vai trò Bếp | hiện ô Trạm bắt buộc | PASS |
| T006 | Manager | chỉ Phục vụ/Bếp; sửa không đổi được vai trò | PASS |
| T009 | Khóa | hộp xác nhận → dòng "Đã khóa" tại chỗ | PASS |
| T009 | Owner, chính mình, Manager→Manager | không có thao tác | PASS |
| T009 | Đặt lại mật khẩu ngắn/không khớp/thành công | lỗi đúng ô; xóa mật khẩu khi xong | PASS |
| T009 | Khóa lỗi 403 | thông báo trong hộp xác nhận | PASS |

Ảnh (API giả qua Playwright): `T005-list-{390,820,1280}.png` (danh sách + thao tác), `T004-form-error-{390,820,1280}.png` (lỗi 422 dưới ô Email).
Ghi chú: chưa chụp trên backend thật (cần MySQL + seeder); xem đề xuất ở báo cáo.
