# Đặc tả tính năng: Đồng bộ lại dữ liệu sau khi nối lại

**Mã PBI**: RT-12
**Hạng mục lộ trình**: RT-12
**Ngày tạo**: 2026-12-14
**Trạng thái**: Sẵn sàng thi công

## Mô tả tổng quan

Khi mất kết nối realtime rồi nối lại, sự kiện đã bỏ lỡ không được phát lại. Màn đang mở phải tải lại danh sách của chính nó (BR-12: "tự kết nối lại và đồng bộ").

## Kịch bản chấp nhận

1. **Given** đã `connected` rồi rớt `offline`, **When** nối lại thành `connected`, **Then** hàm tải lại của màn được gọi đúng một lần.
2. **Given** lần kết nối đầu tiên (`connecting` → `connected`), **Then** KHÔNG gọi tải lại (màn đã tự tải khi mở).
3. **Given** màn rời trang, **Then** không còn gọi tải lại.

## Yêu cầu chức năng

- **FR-001**: Composable `useResyncOnReconnect(reload)` PHẢI gọi `reload` mỗi lần trạng thái về `connected` sau khi đã từng `offline`.
- **FR-002**: PHẢI có test unit cho các kịch bản trên.

## Ngoài phạm vi

Gắn vào từng màn cụ thể (RT-04..RT-08 truyền hàm tải lại của màn mình).
