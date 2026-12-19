# Ghi chú wiki R-06
- Đã làm: báo cáo hủy món theo chi nhánh. API `GET /branches/{branch}/reports/cancellations?from&to&page` (Owner/Manager); màn `/admin/reports/cancellations`.
- Code: `app/be/src/http/handlers/reports.rs`, `app/fe/src/views/admin/CancellationsView.vue`, `app/fe/src/lib/cancellations.ts`.
- Quy tắc mới: đóng bàn (force) hủy món thì ghi người đóng, `cancelled_at`, lý do "Đóng bàn".
- Trang wiki nên cập nhật: báo cáo (nghiệp vụ), xử lý đơn / đóng bàn.
