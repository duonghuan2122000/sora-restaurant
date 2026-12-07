# Đặc tả tính năng: Migration duyệt món riêng chi nhánh

**Mã PBI**: P-01
**Hạng mục lộ trình**: P-01
**Ngày tạo**: 2026-12-07
**Trạng thái**: Nháp

## Mô tả tổng quan

Tạo nền dữ liệu cho quy trình duyệt món riêng chi nhánh (Manager đề xuất, Owner duyệt): thêm cột `approval_status` vào `menu_items` và tạo bảng `item_approvals` lưu lịch sử mỗi lần gửi duyệt/quyết định. Hạng mục này chỉ gồm migration, không có API hay màn hình (sẽ làm ở P-02 và các hạng mục sau).

## Kịch bản & luồng người dùng

### Luồng chính

Đây là hạng mục nền tảng dữ liệu (migration), không có luồng tương tác người dùng trực tiếp. Luồng nghiệp vụ mà dữ liệu này phục vụ (sẽ hiện thực ở các hạng mục sau, theo mục 4.7 `docs/nghiep-vu.md`):

1. Manager tạo/sửa món riêng chi nhánh → món ở trạng thái `draft`.
2. Manager gửi duyệt → `approval_status` chuyển `pending`, hệ thống ghi một dòng vào `item_approvals` với nội dung đề xuất (`proposed`).
3. Owner duyệt → `approval_status` chuyển `approved`, dòng `item_approvals` ghi `decision`, `decided_by`, `decided_at`.
4. Owner từ chối → `approval_status` chuyển `rejected`, dòng `item_approvals` ghi thêm `reject_reason`.

### Kịch bản chấp nhận

1. Chạy migration trên CSDL mới (`migrate:fresh`) → bảng `item_approvals` được tạo, cột `approval_status` xuất hiện trên `menu_items` với giá trị mặc định hợp lệ.
2. Chạy migration trên CSDL đã có dữ liệu `menu_items` hiện hữu (migrate thêm cột) → các dòng cũ không mất dữ liệu, `approval_status` nhận giá trị mặc định không phá vỡ ý nghĩa hiện tại (món chung/món đã có không cần duyệt).
3. Xóa một món đang có bản ghi `item_approvals` liên quan → ràng buộc khóa ngoại không chặn xóa mềm (`menu_items` dùng `deleted_at`), và không mồ côi dữ liệu khi món bị xóa cứng (không áp dụng ở MVP vì chỉ xóa mềm).

### Trường hợp biên

- Món chung (`branch_id` null) không tham gia quy trình duyệt — `approval_status` của món chung nên có giá trị trung lập (không rơi vào `pending`/`rejected`) để không bị hiểu nhầm là đang chờ duyệt.
- Một món riêng có thể có nhiều dòng `item_approvals` theo thời gian (mỗi lần gửi duyệt/sửa lại) — không giới hạn số lượng, không unique theo `item_id`.
- `reject_reason` chỉ bắt buộc có giá trị khi `decision` là từ chối; migration không ép điều này ở tầng CSDL (sẽ kiểm tra ở tầng ứng dụng khi làm API).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có cột `approval_status` trên bảng `menu_items`, nhận một trong các giá trị: `draft`, `pending`, `approved`, `rejected`, hoặc giá trị trung lập cho món không thuộc quy trình duyệt (món chung).
- **FR-002**: Hệ thống PHẢI có bảng `item_approvals` lưu mỗi lần gửi duyệt hoặc sửa món đã duyệt, gồm: món liên quan, nội dung đề xuất, người gửi, thời điểm gửi, quyết định, người quyết định, thời điểm quyết định, lý do từ chối.
- **FR-003**: Khi xóa migration (rollback) hoặc chạy lại trên CSDL rỗng, cấu trúc bảng/cột PHẢI được tạo nhất quán, không lỗi khóa ngoại.
- **FR-004**: Cột/bảng mới KHÔNG được làm hỏng migration và dữ liệu đã có của `menu_items` (migration thêm cột trên bảng đã tồn tại từ C-03).

## Tiêu chí thành công

- **SC-001**: Chạy `migrate:fresh --seed` từ đầu thành công, không lỗi, cho toàn bộ tập migration hiện có cộng thêm migration mới.
- **SC-002**: Toàn bộ test hiện có của dự án vẫn qua sau khi thêm migration (không có hồi quy do đổi cấu trúc `menu_items`).
- **SC-003**: Có ít nhất một test tích hợp xác nhận bảng `item_approvals` và cột `approval_status` tồn tại và lưu/đọc được giá trị đúng như mô tả ở FR-001, FR-002.

## Thực thể chính

- **menu_items.approval_status**: trạng thái duyệt của món (chỉ có ý nghĩa với món riêng chi nhánh `branch_id` khác null).
- **item_approvals**: lịch sử yêu cầu duyệt — `item_id`, `proposed` (JSON nội dung đề xuất: tên/giá/ảnh/mô tả), `submitted_by`, `submitted_at`, `decision`, `decided_by`, `decided_at`, `reject_reason`.

## Giả định

- Giá trị mặc định của `approval_status` khi thêm cột cho dữ liệu cũ (món chung và món riêng đã tồn tại trước khi có quy trình duyệt) là `approved` — coi như đã được duyệt, tránh làm ẩn món đang bán của khách khi migration chạy trên dữ liệu thật. Món riêng tạo mới sau này sẽ khởi tạo `draft` ở tầng ứng dụng (hạng mục P-02), không phải mặc định cột.
- `item_approvals.decision` dùng cùng tập giá trị ý nghĩa như `approval_status` khi quyết định (`approved`/`rejected`), lưu dạng chuỗi để nhất quán với cách dự án lưu `status` ở các bảng khác (không dùng enum CSDL).
- `proposed` lưu dạng JSON (text) theo đúng mô tả ở mục 8 `docs/nghiep-vu.md`, không tách cột riêng cho từng trường đề xuất.
- Không thêm chỉ mục (index) ngoài khóa ngoại ở hạng mục này; việc truy vấn danh sách chờ duyệt (ví dụ lọc theo `decision`/`item_id`) sẽ xem lại nhu cầu cụ thể khi làm API ở P-02/P-03.

## Ngoài phạm vi

- API gửi duyệt, duyệt, từ chối món riêng (thuộc P-02 và các hạng mục sau của làn P).
- Màn quản trị hiển thị danh sách chờ duyệt, thông báo cho Owner.
- Validate nghiệp vụ (bắt buộc lý do khi từ chối, chặn sửa món khi đang chờ duyệt...) — thuộc tầng ứng dụng ở các hạng mục sau.
