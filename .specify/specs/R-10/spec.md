# Đặc tả tính năng: So sánh chi nhánh cạnh nhau

**Mã PBI**: R-10
**Hạng mục lộ trình**: R-10
**Ngày tạo**: 2026-12-24
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Owner xem báo cáo doanh thu toàn chuỗi (R-09) hiện đã có bảng cạnh nhau theo chi nhánh, nhưng chưa làm nổi bật chi nhánh tốt nhất/kém nhất theo từng chỉ số, không sắp xếp được theo cột, và không thấy ngay % chênh lệch so với trung bình chuỗi. R-10 bổ sung phần so sánh trực quan trên cùng màn hình đó, giúp Owner nhận ra chi nhánh cần chú ý nhanh hơn mà không cần tự tính tay.

## Kịch bản & luồng người dùng

### Luồng chính

Owner vào màn "Doanh thu toàn chuỗi" (đã có từ R-09), chọn khoảng ngày như cũ → bảng chi nhánh hiện thêm: dòng trung bình/chi nhánh, đánh dấu chi nhánh cao nhất và thấp nhất ở mỗi cột số liệu, và cho phép bấm tiêu đề cột để sắp xếp tăng/giảm.

### Kịch bản chấp nhận

1. **Given** Owner đang xem báo cáo toàn chuỗi với ≥ 2 chi nhánh có dữ liệu, **When** trang tải xong, **Then** chi nhánh có doanh thu cao nhất được đánh dấu (ví dụ nhãn "Cao nhất") và chi nhánh thấp nhất được đánh dấu riêng ("Thấp nhất"), áp dụng cho từng cột số liệu (phiên, món, doanh thu, TB/phiên) độc lập.
2. **Given** báo cáo đang hiển thị, **When** Owner bấm vào tiêu đề một cột số liệu, **Then** bảng sắp xếp theo cột đó (tăng dần); bấm lần nữa đổi sang giảm dần.
3. **Given** chỉ có 1 chi nhánh có dữ liệu trong khoảng ngày, **When** trang tải xong, **Then** không đánh dấu cao nhất/thấp nhất (không có gì để so sánh), bảng vẫn hiện bình thường.
4. **Given** nhiều chi nhánh có cùng giá trị cao nhất ở một cột, **When** trang tải xong, **Then** mọi chi nhánh bằng giá trị đó đều được đánh dấu "Cao nhất" (không chỉ một).

### Trường hợp biên

- 0 chi nhánh có dữ liệu (chuỗi chưa có chi nhánh hoặc không chi nhánh nào có phiên đã đóng trong khoảng ngày): không đánh dấu, không lỗi.
- Toàn bộ chi nhánh có giá trị 0 ở một cột: giá trị cao nhất = thấp nhất = 0, mọi chi nhánh được đánh dấu cả hai (chấp nhận, vì đúng về mặt dữ liệu).
- Người dùng không phải Owner (Manager/Staff/Kitchen) vẫn không truy cập được màn này (giữ nguyên quyền đã có ở R-09, không nới thêm).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI đánh dấu riêng biệt chi nhánh có giá trị cao nhất và chi nhánh có giá trị thấp nhất ở mỗi cột số liệu (số phiên, số món, doanh thu, doanh thu TB/phiên) trên báo cáo toàn chuỗi, khi có từ 2 chi nhánh có dữ liệu trở lên.
- **FR-002**: Người dùng (Owner) PHẢI có thể sắp xếp bảng chi nhánh theo bất kỳ cột số liệu nào, theo cả hai chiều tăng và giảm.
- **FR-003**: Hệ thống PHẢI hiển thị giá trị trung bình trên mỗi chi nhánh cho từng cột số liệu, để Owner so sánh từng chi nhánh với mặt bằng chung.
- **FR-004**: Hệ thống KHÔNG được đánh dấu cao nhất/thấp nhất khi có ít hơn 2 chi nhánh có dữ liệu.
- **FR-005**: Hệ thống PHẢI giữ nguyên quyền truy cập đã có (chỉ Owner) và nguồn dữ liệu đã có (báo cáo doanh thu toàn chuỗi của R-09); không yêu cầu nhập liệu hay API mới ngoài những gì cần để tính đánh dấu/sắp xếp.

## Tiêu chí thành công

- **SC-001**: Owner xác định được chi nhánh doanh thu cao nhất và thấp nhất trong khoảng ngày đang xem mà không cần tự so sánh số liệu bằng mắt hoặc tính toán thủ công.
- **SC-002**: Owner sắp xếp lại bảng theo một cột bất kỳ và thấy kết quả cập nhật ngay, không phải tải lại trang.
- **SC-003**: Với báo cáo có 1 chi nhánh hoặc 0 dữ liệu, màn hình không hiển thị đánh dấu sai hoặc gây hiểu nhầm.

## Giả định

- "So sánh cạnh nhau" ở mục 9 `docs/nghiep-vu.md` được hiểu là bổ sung tính năng nổi bật/so sánh ngay trên báo cáo doanh thu toàn chuỗi đã có (R-09), không phải một báo cáo chỉ số mới (top món, hủy món, thời gian phục vụ theo chi nhánh) — các báo cáo đó đã có endpoint riêng theo từng chi nhánh (R-04..R-07) và việc so sánh đa chỉ số đầy đủ thuộc "Giai đoạn 2" (ghi ở bảng giai đoạn tại `docs/lo-trinh.md`), ngoài phạm vi 3 giờ của R-10.
- Việc đánh dấu/sắp xếp thực hiện ở phía trình duyệt (dữ liệu đã tải về đủ nhỏ — theo số chi nhánh của chuỗi), không cần thay đổi API đã có của R-09.
- Trung bình/chi nhánh = tổng toàn chuỗi của cột đó chia số chi nhánh có dữ liệu (không tính chi nhánh có 0 phiên là "không có dữ liệu" — mọi chi nhánh trả về từ API đều được tính vào trung bình, vì API trả 0 thay vì bỏ qua).

## Ngoài phạm vi

- Thêm chỉ số so sánh mới ngoài 4 cột đã có ở R-09 (ví dụ top món, hủy món, thời gian phục vụ theo từng chi nhánh cạnh nhau) — thuộc "Báo cáo so sánh chi nhánh đầy đủ" ở Giai đoạn 2.
- Biểu đồ trực quan (cột, đường) — chỉ bảng số liệu.
- Sửa API/N+1 của `chain_revenue` (R-09) — không đụng trừ khi buộc phải đổi để lấy dữ liệu cần thiết (không phát sinh trong hạng mục này).
