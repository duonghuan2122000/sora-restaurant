# Đặc tả tính năng: Sửa món riêng đã duyệt → lưu đề xuất

**Mã PBI**: P-07
**Hạng mục lộ trình**: P-07
**Ngày tạo**: 2026-12-25
**Trạng thái**: Nháp

## Mô tả tổng quan

Khi Manager sửa tên/giá/ảnh/mô tả của một món riêng chi nhánh **đã được Owner duyệt**, thay đổi không được ghi đè ngay lên bản khách đang thấy. Thay vào đó hệ thống lưu lại thành một đề xuất, chờ Owner duyệt lại; trong lúc chờ, khách tiếp tục thấy bản cũ (đã duyệt). Báo hết món / mở bán lại món riêng vẫn không cần duyệt lại như trước.

## Kịch bản & luồng người dùng

### Luồng chính

1. Manager sửa tên/giá/ảnh/mô tả của một món riêng đang Đã duyệt.
2. Hệ thống lưu thay đổi thành một đề xuất chờ duyệt (`edit_pending = true`); món vẫn hiện ở menu khách với giá trị cũ.
3. Owner xem đề xuất, duyệt hoặc từ chối (kèm lý do).
4. Duyệt: giá trị mới được áp dụng, món vẫn ở trạng thái Đã duyệt (không chuyển qua Chờ duyệt nên khách không bị mất món khỏi menu bất kỳ lúc nào).
5. Từ chối: giá trị cũ giữ nguyên, Manager thấy lý do từ chối và có thể gửi đề xuất khác.

### Kịch bản chấp nhận

1. Món Đã duyệt, Manager sửa giá → API trả về giá trị **cũ** (hiển thị khách không đổi), `edit_pending = true`; `GET` menu khách vẫn trả giá cũ.
2. Owner duyệt đề xuất → giá trị mới được áp dụng, `approval_status` vẫn là `approved`, `edit_pending = false`.
3. Owner từ chối đề xuất (kèm lý do) → giá trị cũ giữ nguyên, `approval_status` vẫn `approved`, Manager thấy `reject_reason`.
4. Đang có một đề xuất chờ duyệt mà Manager sửa tiếp → bị từ chối (409), phải chờ Owner quyết định xong mới gửi đề xuất mới.
5. Báo hết món / mở bán lại món riêng Đã duyệt (kể cả đang có đề xuất chờ duyệt) → áp dụng ngay, không cần duyệt.

### Trường hợp biên

- Món đang Nháp hoặc bị Từ chối: sửa vẫn ghi đè trực tiếp như P-02 (chưa từng lên menu khách nên không có gì để giữ nguyên).
- Món đang Chờ duyệt (lần gửi đầu từ Nháp): giữ nguyên luồng P-02/P-04, không áp dụng cơ chế đề xuất của P-07.
- Đề xuất sửa trùng tên với món khác khi Owner duyệt → 422 như luồng duyệt thường.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner/Manager chi nhánh sửa tên, giá, giá so sánh, mô tả, ảnh, nhãn, trạm, khung giờ của món riêng đang Đã duyệt mà không đổi giá trị khách đang thấy ngay lập tức.
- **FR-002**: Hệ thống PHẢI lưu lại đề xuất sửa và cho Owner duyệt/từ chối riêng biệt với việc duyệt món mới.
- **FR-003**: Hệ thống PHẢI áp dụng giá trị đề xuất vào bản hiển thị khi Owner duyệt, và giữ nguyên bản cũ khi Owner từ chối.
- **FR-004**: Hệ thống PHẢI chặn gửi đề xuất sửa mới khi đang có một đề xuất chờ duyệt cho cùng món.
- **FR-005**: Hệ thống KHÔNG được yêu cầu duyệt lại khi chỉ đổi trạng thái Đang bán/Tạm hết của món riêng, kể cả khi đang có đề xuất sửa chờ duyệt.

## Tiêu chí thành công

- **SC-001**: Khách luôn thấy đúng bản đã duyệt gần nhất của món riêng, không bao giờ thấy giá trị đang chờ duyệt hoặc bị mất món khỏi menu trong lúc chờ duyệt lại.
- **SC-002**: Mọi thay đổi tên/giá/ảnh/mô tả lên món đã duyệt đều có dấu vết phê duyệt (ai đề xuất, ai quyết định, khi nào).
- **SC-003**: Báo hết/mở bán lại món riêng có hiệu lực ngay, không phải chờ duyệt trong mọi trường hợp.

## Giả định

- Tái dùng bảng `item_approvals` (đã tạo ở P-01, chú thích sẵn cho cả "sửa món đã duyệt") để lưu đề xuất, không cần cột/bảng mới.
- Không giới hạn số lần bị từ chối trước khi gửi lại; mỗi lần gửi là một dòng mới trong `item_approvals`.

## Ngoài phạm vi

- Xem lịch sử các đề xuất đã bị từ chối trước đó (chỉ giữ dữ liệu, chưa có màn hình riêng).
- Thông báo đẩy/email ngoài kênh thông báo nội bộ đã có từ P-01/P-04.
