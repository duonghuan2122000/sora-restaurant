# Đặc tả tính năng: Composable Echo dùng chung + trạng thái kết nối

**Mã PBI**: RT-03
**Hạng mục lộ trình**: RT-03
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng thi công

## Mô tả tổng quan

Các màn realtime (nhân viên, bếp, khách) cần dùng chung một kết nối Echo và biết trạng thái kết nối. Khi mất mạng, trang hiện "Mất kết nối" và tự nối lại (BR-12); giỏ khách đã lưu trên máy nên không mất dữ liệu.

## Kịch bản chấp nhận

1. **Given** kết nối WebSocket đang mở, **When** xem trang, **Then** trạng thái là `connected`, không hiện banner.
2. **Given** đang kết nối, **When** mạng rớt (pusher báo `unavailable`/`disconnected`/`failed`), **Then** trạng thái `offline` và banner "Mất kết nối" hiện.
3. **Given** đang mất kết nối, **When** pusher tự nối lại thành công, **Then** trạng thái về `connected` và banner ẩn.
4. **Given** nhiều component cùng dùng composable, **Then** chỉ một kết nối Echo được tạo; kết nối chỉ đóng khi component cuối cùng rời trang.

## Yêu cầu chức năng

- **FR-001**: Composable `useEcho()` PHẢI chia sẻ một instance Echo (đếm tham chiếu) và trả `echo` + `state` (`connecting|connected|offline`).
- **FR-002**: Component `ConnectionBanner` PHẢI hiện "Mất kết nối" khi `state` là `offline`, ẩn khi khác.
- **FR-003**: Việc tự nối lại dùng cơ chế sẵn có của pusher-js; composable chỉ phản ánh trạng thái.
- **FR-004**: PHẢI có test unit cho chuyển trạng thái, chia sẻ instance và banner.

## Giả định / ngoài phạm vi

- Đồng bộ lại dữ liệu sau khi nối lại do từng màn (RT-04..RT-08) làm; ở đây chỉ báo trạng thái.
- Chưa gắn banner vào layout cụ thể; các màn RT-04+ dùng `<ConnectionBanner />`.
