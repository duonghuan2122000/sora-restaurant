# Ghi chú wiki: D-05 (Màn bàn + hộp thoại tạo bàn hàng loạt)

**Đã làm**: Màn "Bàn" (`/admin/tables`, Owner/Manager) nhóm bàn theo khu vực, đánh dấu bàn tắt; hộp thoại "Tạo bàn hàng loạt" sinh dãy tên (tiền tố + số, đệm 2 chữ số) và gọi API D-04.

**File code chính**:
- `app/fe/src/lib/tables.ts` (kiểu Table, fetch/bulk create, sinh dãy, validate; giới hạn 50 bàn)
- `app/fe/src/components/admin/TableBulkDialog.vue`
- `app/fe/src/views/admin/TableListView.vue`
- `app/fe/src/router/admin.ts` (route `tables`, managementOnly)

**Quyết định / quy tắc mới**:
- Hộp thoại không có ô số ghế: D-04 dùng mặc định 4 ghế, bật, cho cả lô.
- Chặn tại giao diện: số bắt đầu ≤ số kết thúc, tổng ≤ 50 bàn, chọn khu vực. Tên trùng do API báo hiện nguyên văn ở `errors.names`.
- Chưa có tạo/sửa khu vực trong màn này; chi nhánh chưa có khu vực thì báo tạo khu vực trước.
- Mục "Bàn" trong `adminNav` không còn mờ.

**Trang wiki nên cập nhật**:
- Trang nghiệp vụ quản lý bàn và mã QR (mục 5 của `docs/nghiep-vu.md`): thêm luồng tạo hàng loạt từ giao diện.
- Trang công nghệ frontend (router admin, các màn quản trị đã có): thêm màn Bàn.
- Trang lộ trình: D-05 hoàn tất (được cập nhật bởi `/sora-new-features`).
