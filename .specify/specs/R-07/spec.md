# Đặc tả tính năng: Thời gian phục vụ trung bình

**Mã PBI**: R-07
**Hạng mục lộ trình**: R-07
**Ngày tạo**: 2026-12-20
**Trạng thái**: Nháp

## Mô tả tổng quan
Owner/Manager xem thời gian phục vụ trung bình của một chi nhánh theo từng chặng: gọi → xác nhận → sẵn sàng → phục vụ, để biết khâu nào chậm (docs/nghiep-vu.md mục 9).

## Kịch bản & luồng người dùng
1. Chọn chi nhánh, mở màn "Thời gian phục vụ": thấy 3 chặng và tổng (gọi → phục vụ) của 7 ngày gần nhất.
2. Đổi khoảng ngày: số liệu cập nhật.
3. Không có món đã phục vụ trong khoảng: thấy thông báo trống.

### Trường hợp biên
- Đơn tự xác nhận: chặng gọi → xác nhận bằng 0, vẫn tính.
- Món thiếu mốc của một chặng: không tính vào trung bình chặng đó.
- Món hủy hoặc chưa phục vụ: không tính.

## Yêu cầu chức năng
- **FR-001**: Chỉ Owner/Manager xem được; Manager chỉ chi nhánh được giao.
- **FR-002**: Tính trên các dòng món đã phục vụ, lọc theo ngày phục vụ (giờ VN), mặc định 7 ngày, tối đa 92 ngày.
- **FR-003**: Hiện trung bình từng chặng, trung bình tổng và số dòng món đã tính.
- **FR-004**: Khoảng ngày sai thì báo lỗi rõ ràng.

## Tiêu chí thành công
- **SC-001**: Số liệu khớp phép tính tay trên dữ liệu kiểm thử.
- **SC-002**: Người quản lý nhận ra chặng chậm nhất trên một màn hình, không phải cuộn ngang trên điện thoại.

## Giả định (tự chọn vì không có người để hỏi)
- Đơn vị tính là dòng món (không nhân số lượng): mỗi dòng có một bộ mốc thời gian.
- Gồm món đã phục vụ của cả bàn đang mở (đo vận hành, không phải doanh thu).

## Ngoài phạm vi
- Theo ngày/khung giờ/món/trạm, so sánh chi nhánh, xuất CSV.
