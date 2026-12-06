# Kế hoạch triển khai: Màn bàn + hộp thoại tạo bàn hàng loạt (D-05)

Chế độ gọn (FE một làn, không cần `/sora-plan` riêng). Spec: `.specify/specs/D-05/spec.md`.

## File sẽ thêm/sửa

- `app/fe/src/lib/tables.ts` (mới): kiểu `Table`; `fetchTables(branchId)` (`GET /branches/{id}/tables`); `bulkCreateTables(branchId, {area_id, names})` (`POST /branches/{id}/tables/bulk`); `buildTableNames(prefix, from, to)` sinh `B01…B20` (đệm 2 chữ số, tối đa 50); `validateBulkTables(input)` kiểm tra cục bộ (dãy ngược, > 50 bàn, tiền tố rỗng, chưa chọn khu vực).
- `app/fe/src/components/admin/TableBulkDialog.vue` (mới): form tiền tố / số bắt đầu / số kết thúc / khu vực (select từ `fetchAreas`); dùng `useFormErrors` và `FieldError`; lỗi `errors.names` từ API hiện trong hộp thoại, giữ dữ liệu; nút có trạng thái đang gửi và chặn gửi lặp.
- `app/fe/src/views/admin/TableListView.vue` (mới): lấy chi nhánh từ `auth.currentBranch`; nhóm bàn theo khu vực; nhãn "Tắt" cho bàn `active = false`; nút "Tạo hàng loạt" mở dialog; làm mới danh sách sau khi thành công; trạng thái trống/lỗi/đang tải.
- `app/fe/src/router/admin.ts`: thêm route `tables` (`meta.managementOnly`) trỏ tới `TableListView`, đặt cạnh `areas`.
- Test: `app/fe/src/__tests__/tables.spec.ts` (sinh dãy, validate), `app/fe/src/__tests__/table-view.spec.ts` (nhóm theo khu vực, mở dialog, hiện tên trùng, không gửi lặp).

## Quyết định kỹ thuật

- Không thêm store; dữ liệu bàn/khu vực tải theo chi nhánh đang chọn, giống `AreaListView`.
- Giao diện không tự quyết giá hay token; token QR do server sinh (D-03/D-04).
- Ghi nhận `ApiError.errors.names` như mọi lỗi 422 khác, không parse chuỗi thông báo.
- Mobile-first: danh sách một cột, hộp thoại full-width dưới 768px.

## Rủi ro / BR liên quan

- Trùng tên không phân biệt hoa thường: validate cục bộ chỉ chặn trùng trong lô; trùng với bàn đã có do server báo (D-04 FR-004).
- Lô lớn: giới hạn 50 đồng bộ với D-04 `BULK_MAX`.
- Không liên quan BR thanh toán hay doanh thu.
