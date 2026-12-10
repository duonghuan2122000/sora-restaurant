# Đặc tả: R-03 — Doanh thu theo tuần/tháng

**Mã PBI**: R-03
**Hạng mục lộ trình**: R-03
**Phạm vi**: BE+FE, phụ thuộc R-02.

- API `GET /branches/{branch}/reports/revenue` nhận thêm `group=day|week|month` (mặc định `day`, sai → 422). `date` mỗi dòng là ngày đầu kỳ (tuần bắt đầu thứ Hai, giờ VN); kỳ đầu/cuối chỉ tính phần nằm trong `[from, to]`.
- Mỗi dòng và `totals` có số phiên, số món, doanh thu, trung bình/phiên (đã có từ R-01).
- FE: ô chọn "Xem theo" Ngày/Tuần/Tháng trên màn doanh thu.
- Phân quyền giữ nguyên R-01.
