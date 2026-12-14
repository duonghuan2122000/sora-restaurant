# Plan S-12
- Thêm `app/be/src/http/handlers/table_map.rs` (1 query tổng hợp, gom theo khu vực), đăng ký `GET /branches/{branch}/table-map` trong nhóm SERVICE ở `routes/web.rs`.
- Không migration. Thời gian ngồi tính ở server (`TIMESTAMPDIFF` phút) để FE không lệch múi giờ.
- Tổng món = SUM(qty) món chưa hủy của phiên mở.
