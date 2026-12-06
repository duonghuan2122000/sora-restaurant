# Đặc tả tính năng: API đơn của bàn

**Mã PBI**: H-06
**Hạng mục lộ trình**: H-06
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng thi công

## Mô tả
Khách (nhiều người cùng bàn) đọc được mọi lượt gọi trong phiên bàn của mình, kèm trạng thái và mốc thời gian từng món, và tổng tiền tham khảo (không tính món đã hủy). Theo `docs/nghiep-vu.md` mục 3.6. Phạm vi: BE, chỉ đọc.

## Kịch bản chấp nhận
1. **Given** phiên có 2 lượt gọi **When** `GET /api/customer/sessions/{token}/orders` **Then** 200, các lượt theo thứ tự tạo, mỗi lượt có danh sách món (tên/giá snapshot, số lượng, tùy chọn, ghi chú, trạng thái, mốc thời gian).
2. **Given** có món `cancelled` **Then** món vẫn hiện nhưng `total` không cộng `line_total` của nó.
3. **Given** phiên khác có đơn **Then** không xuất hiện trong kết quả.
4. **Given** token không tồn tại **Then** 404 `invalid_session_token`.
5. **Given** phiên chưa có lượt gọi hoặc đã `closed` **Then** 200 kèm `session.status` để FE hiện "Cảm ơn quý khách".

## Yêu cầu
- **FR-001**: Xác định phiên chỉ qua token phiên (pattern G-01), không nhận id phiên/chi nhánh từ client.
- **FR-002**: Trả `batches[]` (id, source, status, note, created_at, `items[]`), `total` (số nguyên VNĐ), `session.status`.
- **FR-003**: `total` = tổng `line_total` các món khác `cancelled`.

## Ngoài phạm vi
Trang FE (H-07), realtime (RT), tự hủy món, phân trang.
