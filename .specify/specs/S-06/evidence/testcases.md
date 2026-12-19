# Bằng chứng kiểm thử S-06 — UI hủy món + chọn lý do

## Test tự động FE (`app/fe/src/__tests__/cancel-item.spec.ts`, cập nhật `pending-batches.spec.ts`, `kds-board.spec.ts`)

| Task | Kịch bản | Input | Kỳ vọng | Thực tế | Kết quả |
|---|---|---|---|---|---|
| T001 | `validateCancelReason`: tùy chọn được để trống; bắt buộc thì không; tối đa 500 ký tự; trim khoảng trắng | `'   '` (required=false/true), `'a'.repeat(501)`, `'  hết nguyên liệu  '` | null / lỗi yêu cầu lý do / lỗi 500 / null | Đúng kỳ vọng | PASS |
| T002 | Hộp thoại: hiện 3 gợi ý BR-09; món Chờ xác nhận để trống xác nhận được | bấm "Xác nhận hủy" | phát `confirm` với `null` | Đúng kỳ vọng | PASS |
| T002 | Chọn gợi ý hoặc nhập lý do tự do (bỏ khoảng trắng) | chọn "Hết nguyên liệu"; nhập `'  khách về trước  '` | phát `confirm` với `'Hết nguyên liệu'` / `'khách về trước'` | Đúng kỳ vọng | PASS |
| T002 | Món Đang làm bắt buộc lý do; chặn rỗng/toàn khoảng trắng và > 500 ký tự | `'   '`, `'a'.repeat(501)` | không phát `confirm`; hiện lỗi "phải nhập lý do" / "500" | Đúng kỳ vọng | PASS |
| T002 | Hiện lỗi server; nút Thôi phát `close`, không phát `confirm` | `error: 'Không đủ quyền.'` | Hiện lỗi; phát `close` | Đúng kỳ vọng | PASS |
| T003 | Hủy món Chờ xác nhận không lý do: gọi S-05, bỏ món; lượt rỗng biến mất | 1 lượt 1 món; bấm Hủy món → Xác nhận hủy | `cancelItem(2, 10, null)`; không còn lượt; đóng hộp thoại | Đúng kỳ vọng | PASS |
| T003 | Chọn gợi ý lý do: gửi lý do, giữ món khác trong lượt | 2 món, chọn "Làm sai" | `cancelItem(2, 10, 'Làm sai')`; còn món thứ hai | Đúng kỳ vọng | PASS |
| T003 | 409 xung đột: báo lỗi và tải lại danh sách | `ApiError(409, code item_not_cancellable)` | Báo lỗi; `fetchPendingBatches` gọi lần 2; hiện rỗng | Đúng kỳ vọng | PASS |
| T003 | Lỗi quyền/dữ liệu: giữ hộp thoại và hiện lỗi server | `ApiError(403)` | Hiện lỗi trong hộp thoại; lượt giữ nguyên | Đúng kỳ vọng | PASS |
| T003 | Đóng hộp thoại thì không gọi API | bấm Thôi | `cancelItem` không gọi | Đúng kỳ vọng | PASS |
| T004 | Chỉ Owner/Manager thấy nút Hủy món trên KDS; Kitchen/Staff không thấy | 4 vai trò | owner/manager: 1 nút; kitchen/staff: 0 nút | Đúng kỳ vọng | PASS |
| T004 | Món Đang làm: thiếu lý do thì không gọi API | Manager bấm Hủy món → Xác nhận hủy | `cancelItem` không gọi; lỗi "phải nhập lý do" | Đúng kỳ vọng | PASS |
| T004 | Chọn lý do rồi xác nhận: bỏ món khỏi thẻ; thẻ rỗng biến mất | Manager, 2 thẻ; chọn "Hết nguyên liệu" | `cancelItem(2, 1, 'Hết nguyên liệu')`; món/thẻ biến mất | Đúng kỳ vọng | PASS |
| T004 | 409: báo lỗi và tải lại màn bếp | `ApiError(409)` | Báo lỗi; `fetchKitchenItems` gọi lần 2; hiện rỗng | Đúng kỳ vọng | PASS |
| T004 | Chế độ "Gộp món" không có nút hủy | bật Gộp món (Manager) | 0 nút hủy | Đúng kỳ vọng | PASS |

Lệnh chạy đầy đủ (log tại `vitest.log`, `build.log`, `lint.log` cùng thư mục):

- `npm run build` → OK (`✓ built in 1.92s`, gồm type-check `vue-tsc`).
- `npx vitest run` → 75 file / 475 test passed, 0 failed.
- `npm run lint` (oxlint + eslint `--fix`) → sạch, exit 0.

Ghi chú: lần chạy lint đầu báo `vitest(require-mock-type-parameters)` ở `kds-board.spec.ts` (mock `cancelItem` thiếu type parameter) — đã sửa thành `vi.fn<typeof import('@/lib/serviceBatches').cancelItem>()`, chạy lại qua.

## Kiểm thử giao diện thật (agent-browser headless)

- Dựng môi trường tạm cô lập: MySQL 8 container riêng `s06-db` (seed dữ liệu mẫu), BE dựng từ mã nguồn hiện tại (`docker build ./app/be`, cổng 18000), FE `npm run dev` (Vite, cổng 15173, `VITE_API_URL=http://localhost:18000`). Ảnh `sora-be:latest` sẵn trên máy thiếu route S-05 (gọi hủy trả 404) nên đã build lại BE từ worktree.
- Tạo phiên khách + 2 lượt gọi Chờ xác nhận (mỗi lượt: 2 × Phở bò + 1 × Trà đá) qua API khách thật.
- Đăng nhập nhân viên (`staff@sora.test`), mở `/admin/orders`: thấy 2 lượt, mỗi món có nút "Hủy món".
  - Bấm "Hủy món" món Trà đá ở lượt đầu → hộp thoại hiện 3 gợi ý "Khách đổi ý / Làm sai / Hết nguyên liệu", ô lý do, nút Thôi / Xác nhận hủy; chọn "Khách đổi ý" → Xác nhận hủy. Món Trà đá biến mất khỏi lượt. DB: `order_items.id=173 status='cancelled'`, `cancel_reason='Khách đổi ý'`, `cancelled_by=3` (staff).
  - Bấm "Xác nhận" lượt thứ hai → 2 món chuyển `cooking`.
- Đăng xuất, đăng nhập Manager (`manager@sora.test`), chọn chi nhánh Sora Quận 1, mở `/kds`: thấy 2 món Đang làm, mỗi món có nút "Hủy món".
  - Bấm "Hủy món" món Phở bò rồi bấm Xác nhận hủy khi để trống lý do → hiện "Hủy món đang làm phải nhập lý do.", không gọi API (2 món vẫn `cooking`).
  - Chọn gợi ý "Hết nguyên liệu" → chụp ảnh `result.png` (hộp thoại chọn lý do trên màn bếp). Bấm Xác nhận hủy → món biến mất khỏi thẻ (chỉ còn 1 × Trà đá). DB: `order_items.id=174 status='cancelled'`, `cancel_reason='Hết nguyên liệu'`, `cancelled_by=2` (manager).
- Ảnh đại diện: `result.png` (cùng thư mục).
- Ghi chú ngoài phạm vi S-06 (không sửa): sau khi đăng nhập, `/auth/login` trả user không kèm `branches` nên màn chọn chi nhánh tạm báo chưa được giao chi nhánh cho tới khi tải lại trang (khi đó `/auth/me` có `branches`); kiểm thử đã tải lại trang sau khi đăng nhập.
- Đã dọn container/network/ảnh tạm và tắt Vite sau khi kiểm thử.
