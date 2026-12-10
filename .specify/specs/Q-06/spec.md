# Spec: Q-06 — Màn sửa giá hàng loạt + xem trước

**Mã PBI**: Q-06
**Hạng mục lộ trình**: Q-06 (FE, 3 giờ, phụ thuộc Q-05 hđ)

Owner mở `/admin/menu/bulk-price`, chọn cách (% hoặc số tiền, âm để giảm), phạm vi (tất cả / một danh mục / chọn món), bấm Xem trước (`apply=false`) để thấy giá cũ/mới, số chi nhánh giữ giá riêng (BR-13) và món bị bỏ qua; bấm Áp dụng (`apply=true`) để ghi.
- Sửa bất kỳ ô nào xóa bản xem trước; Áp dụng chỉ bật khi có bản xem trước với ít nhất 1 thay đổi.
- Lỗi 422 hiện dưới ô; kiểm tra client: số, khác 0, số nguyên khi theo tiền, phạm vi đủ dữ liệu.
