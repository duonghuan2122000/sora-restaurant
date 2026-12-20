# Ghi chú wiki R-07
- Đã làm: báo cáo thời gian phục vụ trung bình theo chi nhánh. API `GET /branches/{branch}/reports/service-times?from&to` (Owner/Manager); màn `/admin/reports/service-times`.
- Code: `app/be/src/http/handlers/reports.rs`, `app/fe/src/views/admin/ServiceTimesView.vue`, `app/fe/src/lib/serviceTimes.ts`.
- Quy tắc: theo dòng món `served` (mọi phiên), lọc ngày phục vụ giờ VN; thiếu mốc thì không tính chặng đó; đơn tự xác nhận có chặng xác nhận = 0.
- Trang wiki nên cập nhật: báo cáo (nghiệp vụ), trạng thái code.
- Lỗi có sẵn cần hạng mục riêng: `POST /auth/login` không trả `branches` (FE `stores/auth.ts` dùng thẳng kết quả).
