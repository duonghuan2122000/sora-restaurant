# Kế hoạch triển khai: R-10 So sánh chi nhánh cạnh nhau

Chế độ gọn (FE-only, ≤ 3 giờ, không điểm CẦN LÀM RÕ).

## File thêm/sửa

- `app/fe/src/lib/revenue.ts`: thêm hàm thuần `compareBranches(branches)` trả về cho mỗi `branch_id` tập cột (`sessions|items|revenue|avg_per_session`) nào là cao nhất/thấp nhất (so bằng giá trị, có thể nhiều chi nhánh cùng đạt); chỉ tính khi `branches.length >= 2`.
- `app/fe/src/views/admin/ChainRevenueView.vue`:
  - Thêm cột đánh dấu bằng badge nhỏ cạnh số liệu (`Cao nhất`/`Thấp nhất`, dùng `data-testid="mark-high"`/`mark-low"`) dựa trên `compareBranches`.
  - Thêm dòng "Trung bình/chi nhánh" ở cuối bảng (`totals.X / branches.length`, làm tròn), `data-testid="chain-avg-row"`.
  - Thêm sắp xếp: tiêu đề cột số liệu là nút bấm (`<button>`), state `sortBy`/`sortDir` (ref), đổi chiều khi bấm lại cùng cột; danh sách hiển thị = `branches` đã sort theo state, không sửa `report.branches` gốc.
- `app/fe/src/__tests__/chain-revenue-view.spec.ts`: thêm test cho đánh dấu cao/thấp nhất, sắp xếp theo cột, và trường hợp 1 chi nhánh (không đánh dấu).

## Quyết định kỹ thuật

- Tính toán ở FE (đã có đủ dữ liệu từ API R-09), không sửa BE/`chain_revenue` — đúng giả định trong spec, tránh đụng N+1 đã biết.
- `compareBranches` là hàm thuần để test độc lập không cần mount component.
- Giữ nguyên cấu trúc bảng/props hiện có của `ChainRevenueView.vue`, chỉ thêm, không đổi hợp đồng `fetchChainRevenue`.

## Rủi ro / BR liên quan

- Không có BR cụ thể cho báo cáo so sánh (mục 7 không liệt kê BR cho mục 9). Rủi ro chính: nhiều chi nhánh cùng giá trị cao nhất — đã xử lý ở FR-001/kịch bản 4 (đánh dấu tất cả, không chỉ 1).
- Quyền truy cập giữ nguyên của R-09 (route `require_roles(OWNER)`), không đổi gì ở BE nên không phát sinh rủi ro bảo mật mới.
