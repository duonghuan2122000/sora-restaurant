# Đặc tả: E-09 — Khung giờ bán riêng chi nhánh: API + UI

**Mã PBI**: E-09
**Hạng mục lộ trình**: E-09
**Ngày tạo**: 2026-12-19
**Trạng thái**: Đã làm rõ
**Phạm vi**: BE+FE · 3 giờ · phụ thuộc E-02 (đã xong)

## Mô tả tổng quan

Chi nhánh có thể đặt khung giờ bán riêng cho một món của menu chung (vd. chi nhánh A chỉ bán "Bánh mì" 6:00–10:00 dù giáo trình chung bán cả ngày). Không đặt khung giờ riêng thì dùng khung giờ của món dùng chung. Nghiệp vụ mục 4.7 ("ghi đè theo chi nhánh: … khung giờ bán riêng"), BR-08.

## Kịch bản & luồng người dùng

### Luồng chính

- Given Owner/Manager đang ở màn "Menu tại chi nhánh" (`/admin/menu/branch`) với chi nhánh đã chọn, When bấm "Đặt khung giờ riêng" trên một món, nhập giờ bắt đầu và giờ kết thúc (HH:MM), Then chi nhánh dùng khung giờ đó; món ngoài khung giờ hiện "Bán từ …" và không gọi được (BR-08).
- Given món đã có khung giờ riêng, When bấm "Trở về khung giờ chung", Then món dùng lại khung giờ của món chung (hoặc cả ngày nếu món chung không đặt).

### Kịch bản chấp nhận

1. **Given** món chung bán cả ngày, **When** chi nhánh A đặt khung giờ riêng `06:00–10:00`, **Then** ở chi nhánh A món chỉ gọi được trong khoảng `[06:00, 10:00)` giờ VN; chi nhánh B vẫn bán cả ngày.
2. **Given** món chung có khung giờ `06:00–10:00`, **When** chi nhánh A đặt khung giờ riêng `18:00–02:00` (qua nửa đêm), **Then** chi nhánh A bán qua nửa đêm, chi nhánh B giữ `06:00–10:00`.
3. **Given** chi nhánh A đã đặt khung giờ riêng, **When** trở về khung giờ chung, **Then** khung giờ riêng bị xóa và dùng lại khung giờ món chung.
4. **Given** khung giờ riêng đổi, **When** khách tải lại menu / gửi đơn, **Then** thấy/kiểm tra theo khung giờ mới (cache menu khách được làm mới).

### Trường hợp biên

- Chỉ nhập một đầu giờ → lỗi 422 theo trường thiếu; giờ sai định dạng → 422 `time_from`/`time_to`; hai đầu trùng nhau → 422 `time_to`.
- Giờ bắt đầu lớn hơn giờ kết thúc = qua nửa đêm (hợp lệ).
- Món không tồn tại hoặc không phải món chung (món riêng chi nhánh) → 404.
- Manager không được giao chi nhánh / vai trò staff, kitchen → 403.
- Món chung xóa mềm: bản ghi ghi đè cũ không còn hiển thị trong danh sách.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu khung giờ bán riêng (`time_from`, `time_to`) theo cặp (chi nhánh, món chung); không có ghi đè = dùng khung giờ món chung.
- **FR-002**: Owner và Manager (chi nhánh được giao) PHẢI xem được danh sách món đang có khung giờ riêng tại chi nhánh, đặt khung giờ riêng, và trở về khung giờ chung.
- **FR-003**: Hệ thống PHẢI kiểm tra khung giờ theo cùng luật với món chung (HH:MM 00:00–23:59, đủ hai đầu, hai đầu khác nhau, qua nửa đêm khi bắt đầu > kết thúc) và trả lỗi 422 theo đúng tên trường.
- **FR-004**: Mọi thay đổi khung giờ riêng PHẢI ghi nhật ký (ai, chi nhánh, món, giá trị cũ → mới) với hành động `branch_item.hours`.
- **FR-005**: Khung giờ bán hiệu lực của món tại chi nhánh PHẢI là khung giờ riêng nếu có, ngược lại là khung giờ món chung; dùng chung cho menu khách (nhãn "Bán từ …, không gọi được") và kiểm tra khi gửi đơn (BR-08).
- **FR-006**: Giao diện màn "Menu tại chi nhánh" PHẢI hiển thị khung giờ hiệu lực, đánh dấu món dùng khung giờ riêng, cho nhập giờ riêng với kiểm tra phía client, và nút "Trở về khung giờ chung"; lỗi API giữ nguyên trạng thái cũ và báo lỗi tiếng Việt.

## Tiêu chí thành công

- **SC-001**: Quản lý đặt hoặc bỏ khung giờ riêng cho một món trong tối đa 3 bước và thấy kết quả ngay trên màn hình.
- **SC-002**: Ngoài khung giờ riêng, khách không gửi được đơn cho món đó và thấy nhãn "Bán từ …"; trong khung giờ thì gọi bình thường.
- **SC-003**: Thay đổi ở chi nhánh A không ảnh hưởng chi nhánh B.

## Thực thể chính

- **Ghi đè khung giờ theo chi nhánh**: thuộc bản ghi ghi đè (chi nhánh, món) hiện có, thêm `time_from` và `time_to` (rỗng = dùng khung giờ món chung).

## Giả định

- Phạm vi chỉ ghi đè khung giờ của **món chung** theo chi nhánh (giống giá riêng E-03); khung giờ hiển thị của danh mục và món riêng chi nhánh nằm ngoài phạm vi.
- Trở về khung giờ chung nghĩa là xóa cả hai đầu giờ về rỗng, không lưu bản sao khung giờ chung.
- Hợp đồng API theo khuôn mẫu E-03: `GET /branches/{branch}/item-hours`, `PUT /branches/{branch}/item-hours/{item}` body `{time_from, time_to}`, `DELETE /branches/{branch}/item-hours/{item}`.
- Không có [CẦN LÀM RÕ].

## Ngoài phạm vi

- Khung giờ riêng cho danh mục theo chi nhánh.
- Giờ mở cửa chi nhánh (B-05/B-06) và lịch ngày nghỉ.
- Dời khung giờ tự động theo ngày lễ.
