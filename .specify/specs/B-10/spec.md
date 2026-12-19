# Đặc tả tính năng: Bằng chứng giao diện màn thương hiệu trên backend thật

**Mã PBI**: B-10
**Hạng mục lộ trình**: B-10
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Bổ sung bằng chứng giao diện thật cho màn Thương hiệu (B-02) khi chạy với máy chủ và cơ sở dữ liệu thật (dữ liệu mẫu từ seeder), thay cho bằng chứng trước đây chỉ có log kiểm thử giao diện giả lập. Người đọc là chủ dự án/nhóm kiểm thử muốn thấy tận mắt màn `/admin/brand` hoạt động đúng ở điện thoại, iPad và laptop, và biết ngay lỗi nào còn tồn tại.

## Kịch bản & luồng người dùng

### Luồng chính

- Dựng hệ thống thật (cơ sở dữ liệu + dữ liệu mẫu từ seeder, máy chủ API, giao diện quản trị), mở trình duyệt tự động bằng tài khoản Owner mẫu.
- Vào `/admin/brand`, xem thông tin đang lưu, sửa, gây lỗi theo ô, tải logo/ảnh bìa thật; chụp ảnh màn hình ở ba độ rộng 390, 820 và 1280 px.
- Đăng nhập lần lượt các vai trò khác (quản lý, phục vụ, bếp) để xác nhận mục "Thương hiệu" không xuất hiện và mở trực tiếp thì bị chuyển đi.
- Ghi lại đầy đủ test case, ảnh và mọi lỗi phát hiện; không sửa mã ứng dụng trong hạng mục này.

### Kịch bản chấp nhận

1. **Given** Owner (`owner@sora.test`) từ seeder, **When** mở `/admin/brand` ở 390, 820, 1280 px, **Then** có ảnh màn hình cho từng độ rộng, form hiện đúng giá trị đang lưu và không cuộn ngang.
2. **Given** Owner đang ở màn Thương hiệu, **When** sửa tên/màu và lưu, **Then** có ảnh/ghi chú cho thấy thông báo thành công và tải lại trang vẫn thấy giá trị mới.
3. **Given** Owner nhập tên rỗng hoặc màu sai dạng, **When** bấm Lưu, **Then** có ảnh lỗi tiếng Việt hiện đúng dưới ô sai; tương tự với lỗi do máy chủ trả theo ô.
4. **Given** Owner chọn logo và ảnh bìa thật (JPG/PNG/WebP ≤ 5 MB), **When** tải lên và lưu, **Then** ghi nhận kết quả thật (ảnh xem trước, đường dẫn lưu); nếu không tải được thì ghi lỗi cụ thể.
5. **Given** tài khoản quản lý, phục vụ hoặc bếp, **When** vào menu quản trị, **Then** không thấy mục "Thương hiệu"; mở trực tiếp `/admin/brand` thì bị chuyển về `/admin` (có ảnh/ghi chú).
6. **Given** toàn bộ ảnh đã chụp, **When** xem thư mục bằng chứng, **Then** ảnh nằm ở `.specify/specs/B-02/evidence/` theo quy ước tên rõ ràng, kèm file test case và file ghi lỗi (nếu có).

### Trường hợp biên

- Backend thật không chạy được trong môi trường (thiếu cơ sở dữ liệu, thiếu kho lưu file, cổng bận) → ghi rõ phần nào chưa chụp được và lý do, không dùng ảnh giả/mock thay thế.
- Seeder thiếu trường thời gian hoặc dữ liệu mẫu gây lỗi đăng nhập → ghi thành lỗi, có thể vá tạm dữ liệu cục bộ như cách đã làm ở A-14, không sửa seeder/code.
- Kho lưu file ảnh không truy cập được từ trình duyệt (xem lỗi B-11) → ghi nhận là lỗi chặn tải ảnh, vẫn hoàn tất các phần còn lại.
- Môi trường tự động hóa trình duyệt không dùng được → ghi rõ, không giả ảnh.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có ảnh chụp `/admin/brand` ở ba độ rộng 390, 820 và 1280 px với tài khoản Owner từ seeder.
- **FR-002**: Bằng chứng PHẢI bao phủ trạng thái xem dữ liệu đang lưu, sửa và lưu thành công, lỗi theo ô (cả kiểm tra phía giao diện lẫn lỗi máy chủ trả về), và tải logo/ảnh bìa thật.
- **FR-003**: Bằng chứng PHẢI xác nhận các vai trò khác Owner (quản lý, phục vụ, bếp) không thấy mục "Thương hiệu" và không vào được `/admin/brand`.
- **FR-004**: Ảnh và ghi chú bằng chứng PHẢI được lưu ở `.specify/specs/B-02/evidence/`, kèm file test case mô tả từng bước và kết quả.
- **FR-005**: Mọi lỗi phát hiện khi chạy thật PHẢI được ghi vào file ghi lỗi trong thư mục bằng chứng của hạng mục; hạng mục này KHÔNG sửa mã ứng dụng (lỗi chỉ ghi nhận).

## Tiêu chí thành công

- **SC-001**: Có đủ 3 ảnh (hoặc nhiều hơn) cho từng kịch bản chính ở cả 3 độ rộng, mỗi ảnh mở xem được và đúng màn hình mô tả.
- **SC-002**: 100% kịch bản chấp nhận ở trên có dòng kết quả PASS/FAIL kèm ảnh hoặc lý do không chụp được.
- **SC-003**: Không có ảnh hoặc kết quả bịa đặt; mọi bước chạy đều truy vết được qua file test case/log.

## Thực thể chính

- Thương hiệu (1 bản ghi từ seeder: tên, màu, logo, ảnh bìa).
- Tài khoản mẫu từ seeder: `owner@sora.test`, `manager@sora.test`, `staff@sora.test`, `kitchen@sora.test`.

## Giả định

- [Tự chọn] Dùng đúng tài khoản mẫu trong seeder (mật khẩu `password` của môi trường dev/test); không tạo tài khoản mới, không đổi seeder.
- [Tự chọn] Hạng mục chỉ chụp bằng chứng và ghi lỗi, không sửa code ứng dụng — lỗi phát hiện (nếu có) để hạng mục khác hoặc người dùng quyết định.
- [Tự chọn] Ảnh đặt tên theo mẫu `brand-<trạng-thái>-<độ-rộng>.png` trong `.specify/specs/B-02/evidence/` (theo tiêu chí xong của lộ trình).
- [Tự chọn] Công cụ trình duyệt tự động là `agent-browser` (theo CLAUDE.md); môi trường không có thì ghi nhận không chụp được.

## Ngoài phạm vi

- Sửa lỗi giao diện/backend phát hiện được (ghi lại, không sửa).
- Chụp lại các màn khác (chi nhánh, tài khoản, menu...).
- Thay đổi nghiệp vụ, seeder, tài liệu lộ trình/wiki (chế độ `--batch`).
