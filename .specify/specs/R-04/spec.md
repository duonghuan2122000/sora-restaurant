# Đặc tả tính năng: API top món bán chạy / bán ế

**Mã PBI**: R-04
**Hạng mục lộ trình**: R-04
**Ngày tạo**: 2026-12-10
**Trạng thái**: Hoàn thành (BE)

## Mô tả
Owner/Manager xem top món bán chạy hoặc bán ế của một chi nhánh theo số lượng hoặc giá trị, lọc theo danh mục và khung giờ (docs/nghiep-vu.md mục 9). Tính món `served` của phiên `closed`, cùng định nghĩa doanh thu với R-01.

## Hợp đồng
`GET /branches/{branch}/reports/top-items?from&to&category_id&hour_from&hour_to&sort=best|worst&by=qty|revenue&limit` (cookie session; owner/manager + `require_branch`).
- `from`/`to` như R-01 (giờ VN, mặc định 7 ngày, tối đa 92 ngày). `hour_from <= giờ gọi món (VN) < hour_to`, mặc định 0..24. `limit` 1..50, mặc định 10. Sai tham số: 422.
- Trả `items[]`: `item_id`, `name`, `category_id`, `qty`, `revenue`. `worst` gồm cả món chưa bán được phần nào.

## Kịch bản chấp nhận
1. Phiên mở, món hủy, chi nhánh khác không tính; sắp xếp đúng.
2. `sort=worst` hiện món doanh số 0; lọc danh mục đúng.
3. Manager chi nhánh khác 403; Staff 403; tham số sai 422.
