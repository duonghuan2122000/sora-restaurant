# Đặc tả tính năng: API doanh thu theo ngày của chi nhánh

**Mã PBI**: R-01
**Hạng mục lộ trình**: R-01
**Ngày tạo**: 2026-12-09
**Trạng thái**: Nháp

## Mô tả
Owner/Manager xem doanh thu theo ngày của một chi nhánh. "Doanh thu" = tổng `line_total` món `served` của các phiên bàn `closed` (docs/nghiep-vu.md mục 9). Manager chỉ thấy chi nhánh được giao.

## Hợp đồng
`GET /branches/{branch}/reports/revenue?from=YYYY-MM-DD&to=YYYY-MM-DD` (cookie session; owner/manager + `require_branch`).
- Ngày tính theo giờ Việt Nam (UTC+7), ngày của phiên = ngày `closed_at`. Mặc định 7 ngày gần nhất tính cả hôm nay. Tối đa 92 ngày.
- Trả `days[]` đủ mọi ngày trong khoảng (ngày trống = 0): `date`, `sessions`, `items`, `revenue`, `avg_per_session`; và `totals`.

## Kịch bản chấp nhận
1. Owner xem chi nhánh bất kỳ: số liệu đúng, món hủy và phiên chưa đóng không tính.
2. Manager xem chi nhánh được giao: OK; chi nhánh khác: 403.
3. Staff/Kitchen/chưa đăng nhập: bị chặn.
4. Ngày trống trả 0; phiên toàn món hủy vẫn tính vào `sessions` với doanh thu 0.
5. Khoảng sai (from > to, sai định dạng, > 92 ngày): 422.
