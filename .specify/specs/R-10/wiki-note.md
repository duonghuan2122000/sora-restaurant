# Ghi chú wiki — R-10 So sánh chi nhánh cạnh nhau (Owner)

- Đã làm: bổ sung so sánh trực quan lên màn "Doanh thu toàn chuỗi" (R-09) — đánh dấu chi nhánh cao nhất/thấp nhất ở mỗi cột số liệu, dòng trung bình/chi nhánh, sắp xếp theo cột. Không sửa API/BE, không đụng N+1 đã biết của `chain_revenue`.
- File code chính:
  - `app/fe/src/lib/revenue.ts` — hàm thuần `compareBranches()` + `COMPARE_COLUMNS`/`CompareColumn` (tính cao nhất/thấp nhất phía trình duyệt, ≥ 2 chi nhánh có dữ liệu mới đánh dấu).
  - `app/fe/src/views/admin/ChainRevenueView.vue` — thêm badge "Cao nhất"/"Thấp nhất" (`data-testid="mark-high"`/`"mark-low"`), dòng `chain-avg-row`, tiêu đề cột bấm được để sắp xếp tăng/giảm.
  - `app/fe/src/__tests__/chain-revenue-view.spec.ts` — thêm 3 test: đánh dấu + trung bình, không đánh dấu khi 1 chi nhánh, sắp xếp theo cột.
- Quyết định/quy tắc mới: nhiều chi nhánh cùng giá trị cao/thấp nhất ở một cột đều được đánh dấu (không chỉ 1); tính toán hoàn toàn ở FE, không thêm API mới.
- Trang wiki nên cập nhật: trang mô tả làn R (báo cáo) — phần R-09/chain revenue nên ghi thêm là R-10 đã mở rộng FE với so sánh/sắp xếp, vẫn dùng chung endpoint `GET /reports/revenue/chain`.
