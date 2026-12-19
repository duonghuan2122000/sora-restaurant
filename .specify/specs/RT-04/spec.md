# Đặc tả tính năng: Sự kiện lượt gọi mới → màn nhân viên

**Mã PBI**: RT-04
**Hạng mục lộ trình**: RT-04
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng thi công

## Mô tả tổng quan

Khi khách gửi một lượt gọi mới (hoặc nhân viên thêm món hộ khách tạo lượt chờ xác nhận), màn nhân viên — danh sách "Đơn chờ xác nhận" của chi nhánh — phải tự cập nhật trong dưới 2 giây, không cần nhân viên bấm làm mới hay chờ nhịp thăm dò. Đây là hạng mục realtime đầu tiên gắn sự kiện nghiệp vụ thật vào kênh `branch.{id}.service` (RT-01) và composable Echo dùng chung (RT-03).

## Kịch bản & luồng người dùng

### Luồng chính

Nhân viên đang mở màn "Đơn chờ xác nhận" của chi nhánh mình. Khách quét QR, chọn món và gửi lượt gọi. Trong dưới 2 giây, lượt gọi mới xuất hiện trong danh sách chờ xác nhận trên màn của mọi nhân viên/quản lý đang xem chi nhánh đó, không cần thao tác gì thêm.

### Kịch bản chấp nhận

1. **Given** nhân viên đang mở "Đơn chờ xác nhận" của chi nhánh A, **When** khách gửi lượt gọi mới ở chi nhánh A (chi nhánh đang tắt tự động xác nhận), **Then** lượt gọi mới xuất hiện trong danh sách của nhân viên đó trong dưới 2 giây.
2. **Given** nhân viên đang mở màn của chi nhánh A, **When** khách gửi lượt gọi mới ở chi nhánh B, **Then** màn nhân viên chi nhánh A không đổi (chỉ nhận thông báo của chi nhánh mình).
3. **Given** khách gửi lại đúng lượt gọi cũ (cùng khóa chống trùng, mạng chập chờn) hoặc lượt gọi bị từ chối do dữ liệu sai, **Then** không có thông báo mới nào được phát.
4. **Given** chi nhánh bật tự động xác nhận, **When** khách gửi lượt gọi mới, **Then** lượt gọi không nằm ở trạng thái chờ xác nhận và không phát thông báo cho màn "Đơn chờ xác nhận".
5. **Given** nhân viên mở màn, **When** kết nối realtime mất rồi tự nối lại, **Then** màn hiện "Mất kết nối" khi đang mất (RT-03) và tự tải lại danh sách khi nối lại xong (RT-12).
6. **Given** nhân viên đổi sang chi nhánh khác đang làm, **When** có lượt gọi mới ở chi nhánh mới chọn, **Then** màn nhận thông báo và cập nhật theo chi nhánh mới; không còn nhận thông báo của chi nhánh cũ.
7. **Given** nhân viên rời khỏi màn, **When** có lượt gọi mới, **Then** màn không còn nghe thông báo và không gọi tải dữ liệu.

### Trường hợp biên

- Không chọn được chi nhánh (chủ chuỗi nhiều chi nhánh chưa chọn) → màn không mở kết nối nghe kênh chi nhánh nào, vẫn hiện lời nhắc chọn chi nhánh như hiện tại.
- Sự kiện đến khi danh sách đang tải hoặc đang sửa một lượt → tải lại danh sách không làm mất trạng thái đang sửa (hoặc tải lại xong vẫn hiện đủ lượt mới); lỗi tải lại chỉ hiện thông báo lỗi như hiện tại, không làm sập màn.
- Hai lượt gọi mới liên tiếp trong thời gian rất ngắn → màn vẫn hiện đủ cả hai lượt.
- Nhân viên thêm món hộ khách tạo lượt chờ xác nhận (S-15) → cũng là lượt gọi mới, các màn nhân viên khác của chi nhánh cập nhật theo cùng cơ chế.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI phát một thông báo realtime tới kênh chi nhánh tương ứng mỗi khi một lượt gọi mới ở trạng thái chờ xác nhận được tạo thành công (từ khách hoặc từ nhân viên thêm hộ).
- **FR-002**: Hệ thống KHÔNG ĐƯỢC phát thông báo khi yêu cầu gửi lại trùng lượt cũ, khi tạo lượt thất bại, hoặc khi chi nhánh bật tự động xác nhận (lượt không nằm chờ).
- **FR-003**: Thông báo PHẢI được phát tới mọi người dùng được phép nghe kênh `branch.{id}.service` của đúng chi nhánh tạo lượt, và chỉ chi nhánh đó.
- **FR-004**: Màn "Đơn chờ xác nhận" PHẢI tự cập nhật danh sách ngay khi nhận thông báo, không cần nhân viên thao tác, với độ trễ từ lúc khách gửi thành công tới lúc màn hiện lượt mới dưới 2 giây.
- **FR-005**: Màn PHẢI hiện "Mất kết nối" khi mất kết nối realtime và tự tải lại danh sách sau khi nối lại (BR-12).
- **FR-006**: Màn PHẢI ngừng nghe thông báo khi rời trang và chuyển đúng kênh khi đổi chi nhánh làm việc.
- **FR-007**: PHẢI có bằng chứng kiểm thử tự động cho: phát thông báo đúng kênh/đúng dữ liệu khi tạo lượt chờ xác nhận; không phát khi gửi lại trùng hoặc tự động xác nhận; màn nhân viên cập nhật khi nhận thông báo; rời trang thì ngừng nghe.

## Tiêu chí thành công

- **SC-001**: Lượt gọi mới xuất hiện trên màn nhân viên đang mở trong dưới 2 giây kể từ lúc khách gửi thành công (đo bằng sự kiện phát ngay, không chờ nhịp thăm dò).
- **SC-002**: 100% lượt gọi chờ xác nhận mới đều tới được màn của mọi nhân viên/quản lý đang mở đúng chi nhánh; không có thông báo thừa cho chi nhánh khác.
- **SC-003**: Hạng mục hoàn thành trong 2 giờ làm việc.

## Thực thể chính

- **Lượt gọi mới (thông báo)**: mã lượt gọi, mã phiên bàn, chi nhánh, tên bàn, nguồn (khách/nhân viên), ghi chú lượt, thời điểm tạo. Màn nhân viên dùng thông báo để biết cần tải lại danh sách chờ xác nhận của chi nhánh mình.

## Giả định

- Chỉ phát thông báo cho lượt gọi **đang chờ xác nhận** (chi nhánh tắt tự động xác nhận) — đúng phạm vi màn "Đơn chờ xác nhận"; các trạng thái sau xác nhận thuộc RT-05/RT-11.
- Gửi lại trùng khóa (BR-03) trả về lượt cũ, không phải lượt mới nên không phát thông báo.
- Sự kiện dùng chế độ phát ngay (`immediately`) theo `docs/yeu-cau-phi-chuc-nang.md` mục 1.4 để đạt trễ dưới 2 giây mà không phụ thuộc nhịp queue worker.
- Màn nhân viên chỉ làm mới danh sách chờ xác nhận bằng dữ liệu từ server (không tự chèn dữ liệu từ thông báo), để luôn khớp thứ tự/danh sách thật và tránh trùng lặp.
- Kênh thử tạm của N-05/N-03 (`spike.*`) giữ nguyên trong hạng mục này; dọn khi không còn test/spike nào dùng.

## Ngoài phạm vi

- Âm thanh báo lượt gọi mới (RT-09), nhắc quá 3 phút (RT-10).
- Sự kiện đã xác nhận / hủy món cho bếp (RT-05), trạng thái món cho khách (RT-06).
- Gọi nhân viên (RT-11), đồng bộ menu (RT-08).
- Dọn kênh/route thử tạm `spike.*` của N-03/N-05.
- Xác nhận/hủy/sửa lượt ở màn nhân viên (đã có ở S-02..S-06).
