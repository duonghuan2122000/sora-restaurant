# Đặc tả tính năng: Middleware kiểm vai trò

**Mã PBI**: A-04
**Hạng mục lộ trình**: A-04
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mỗi nhóm chức năng nội bộ (quản trị menu, phục vụ, bếp, cài đặt chuỗi…) chỉ dành cho một số vai trò nhất định (`docs/nghiep-vu.md` mục 2). Hạng mục này tạo một cơ chế chung để **khai báo vai trò được phép ngay ở nhóm đường dẫn**, chặn người không đủ quyền trước khi chức năng chạy, để các hạng mục sau (B, C, D, E, S, K…) chỉ cần gắn khai báo thay vì tự kiểm tra.

## Kịch bản & luồng người dùng

### Luồng chính

1. Người phát triển khai báo một nhóm chức năng chỉ cho phép một tập vai trò (ví dụ "Owner + Manager").
2. **Given** người dùng đã đăng nhập với vai trò nằm trong tập đó **When** gọi chức năng trong nhóm **Then** chức năng chạy bình thường.
3. **Given** người dùng đã đăng nhập với vai trò khác **When** gọi chức năng **Then** bị từ chối với lỗi "không có quyền" (403, mã `forbidden`, thông báo tiếng Việt), chức năng không chạy.
4. **Given** chưa đăng nhập **When** gọi chức năng **Then** bị từ chối "chưa đăng nhập" (401, mã `unauthenticated`).

### Kịch bản chấp nhận

1. **Given** chức năng tải ảnh dành cho Owner + Manager **When** Owner gọi **Then** thành công.
2. **Given** cùng chức năng **When** Manager gọi **Then** thành công.
3. **Given** cùng chức năng **When** Staff hoặc Kitchen gọi **Then** 403 `forbidden`.
4. **Given** cùng chức năng **When** khách chưa đăng nhập gọi **Then** 401 `unauthenticated`.
5. **Given** bộ khai báo nhóm vai trò dùng chung **Then** có sẵn các nhóm theo bảng phân quyền: chỉ Owner; Owner + Manager (quản lý); Owner + Manager + Staff (phục vụ); Owner + Manager + Kitchen (bếp); mọi vai trò nội bộ.

### Trường hợp biên

- Tài khoản bị khóa (`active = false`) trong lúc còn phiên → coi như chưa đăng nhập (401), theo hành vi đã có từ A-01.
- Tài khoản có giá trị vai trò lạ, không thuộc 4 vai trò → luôn bị từ chối (403), kể cả ở nhóm "mọi vai trò nội bộ".
- Một chức năng nằm trong nhiều lớp khai báo lồng nhau → phải thỏa mọi lớp.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho phép khai báo danh sách vai trò được phép cho một nhóm đường dẫn hoặc một đường dẫn đơn lẻ.
- **FR-002**: Hệ thống PHẢI trả 401 `unauthenticated` khi chưa đăng nhập vào chức năng có khai báo vai trò.
- **FR-003**: Hệ thống PHẢI trả 403 `forbidden` kèm thông báo tiếng Việt khi vai trò không nằm trong danh sách, và không chạy chức năng.
- **FR-004**: Hệ thống PHẢI cung cấp sẵn các nhóm vai trò dùng chung theo bảng phân quyền ở `docs/nghiep-vu.md` mục 2 (chỉ Owner; quản lý; phục vụ; bếp; mọi vai trò nội bộ).
- **FR-005**: Hệ thống PHẢI từ chối mọi vai trò không thuộc `owner`/`manager`/`staff`/`kitchen`.
- **FR-006**: Chức năng tải ảnh (logo, ảnh bìa, ảnh món) PHẢI chỉ cho Owner và Manager dùng.

## Tiêu chí thành công

- **SC-001**: 100% các tổ hợp vai trò × nhóm trong bộ kiểm thử cho kết quả đúng bảng phân quyền (cho phép / 403 / 401).
- **SC-002**: Thêm kiểm tra vai trò cho một nhóm chức năng mới chỉ cần 1 dòng khai báo.
- **SC-003**: Mọi kiểm thử đã có trước đó vẫn qua.

## Thực thể chính

- **Người dùng (users)**: thuộc tính `role` ∈ {owner, manager, staff, kitchen}, `active`. Không thay đổi cấu trúc dữ liệu.

## Giả định

- Đăng nhập dùng phiên cookie nhóm `web` đã có (A-01); khai báo vai trò dùng cho các nhóm đường dẫn có phiên.
- Kiểm tra chi nhánh được giao (staff chi nhánh A đọc dữ liệu chi nhánh B) không thuộc hạng mục này (A-05).
- Chức năng tải ảnh hiện chưa phân quyền; giới hạn Owner + Manager là phù hợp vì chỉ hai vai trò này sửa thương hiệu/menu/món riêng.

## Ngoài phạm vi

- Kiểm tra chi nhánh được giao, trạm bếp (A-05, A-08).
- Quy tắc theo từng bản ghi (chính sách chi tiết của từng chức năng).
- Giao diện frontend.
