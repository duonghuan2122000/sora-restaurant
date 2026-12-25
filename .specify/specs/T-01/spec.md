# Đặc tả tính năng: Test phiên đăng nhập hết hạn/bị khóa giữa chừng bị từ chối

**Mã PBI**: T-01
**Hạng mục lộ trình**: T-01
**Ngày tạo**: 2026-12-25
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Bổ sung bộ test hồi quy cho A-02: đảm bảo một session đã hết hạn (bị xóa/hết hạn trong DB) hoặc thuộc tài khoản vừa bị khóa giữa chừng không còn dùng được để gọi API — server phải trả 401 `unauthenticated`, không cho phép dùng tiếp session cũ.

## Kịch bản & luồng người dùng

### Luồng chính

1. Đăng nhập hợp lệ → nhận session/cookie → gọi một API cần đăng nhập → 200.
2. Session đó hết hạn (giả lập bằng cách xóa/sửa bản ghi session trong DB) → gọi lại đúng API bằng cookie cũ → 401 `unauthenticated`.
3. Đăng nhập lại bằng tài khoản đó → Owner/Manager khóa tài khoản này giữa phiên đang mở (A-09) → request tiếp theo bằng session cũ → 401.

### Kịch bản chấp nhận

1. **Given** user đã đăng nhập và có session hợp lệ, **When** gọi API bất kỳ cần xác thực, **Then** trả về 200.
2. **Given** session của user đã bị xóa/hết hạn trong DB, **When** gọi lại API cũ bằng cookie của session đó, **Then** trả về 401 với mã lỗi `unauthenticated`, và session đó không dùng lại được cho bất kỳ request nào khác.
3. **Given** user có session đang mở và tài khoản vừa bị Owner/Manager khóa, **When** gọi API bằng session cũ đó, **Then** trả về 401.

### Trường hợp biên

- Session hết hạn nhưng request đi kèm cookie đã hết hạn ở tầng trình duyệt (không áp dụng vì test gọi API trực tiếp, không qua trình duyệt).
- Tài khoản bị khóa nhưng chưa có request nào gửi lại sau khi khóa — không thuộc phạm vi, chỉ cần test request đầu tiên sau khi khóa.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI từ chối (401 `unauthenticated`) mọi request dùng session đã bị xóa/hết hạn trong DB.
- **FR-002**: Hệ thống PHẢI từ chối (401) mọi request dùng session của tài khoản đã bị khóa, kể cả khi session đó được tạo trước thời điểm khóa.
- **FR-003**: Việc từ chối ở FR-001/FR-002 PHẢI có test tự động xác nhận bằng `cargo test`, không phụ thuộc thời gian chờ thật.

## Tiêu chí thành công

- **SC-001**: Bộ test mới chạy bằng `cargo test`, không cần trình duyệt, pass 100% và đỏ nếu hành vi từ chối session bị gỡ bỏ.
- **SC-002**: Người xác nhận phiên hết hạn/tài khoản bị khóa không thể tiếp tục gọi được bất kỳ API nào bằng session cũ.

## Giả định

- Cơ chế từ chối tài khoản bị khóa (A-09) đã có sẵn trong code; T-01 chỉ thêm test hồi quy, không sửa logic nghiệp vụ.
- "Xóa/làm hết hạn session trong DB" thao tác trực tiếp lên bảng lưu session (không cần chờ TTL thật) để mô phỏng hết hạn.

## Ngoài phạm vi

- Không thay đổi cơ chế khóa tài khoản (A-09) hay cơ chế session hiện có.
- Không kiểm thử giao diện (test thuần BE qua `cargo test`, không dùng agent-browser).
