# Đặc tả tính năng: Quy tắc Manager tạo nhân viên và gán trạm cho bếp

**Mã PBI**: A-08
**Hạng mục lộ trình**: A-08
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Hoàn thiện quy tắc quản lý nhân viên của A-07: Manager chỉ tạo/sửa được nhân viên Staff/Kitchen trong chi nhánh mình được giao (bộ kiểm thử đầy đủ các trường hợp bị chặn), và vai trò Bếp/Bar (Kitchen) được gán đúng một chi nhánh với một trạm chế biến (Bếp, Bar, Quầy) để màn hình bếp chỉ hiện món của trạm đó (`docs/nghiep-vu.md` mục 2, mục 6).

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner/Manager tạo tài khoản Kitchen: chọn đúng một chi nhánh và một trạm (Bếp/Bar/Quầy).
2. Owner/Manager đổi trạm của nhân viên Kitchen (trong phạm vi chi nhánh mình).
3. Manager cố tạo/sửa vượt quyền (vai trò Manager/Owner, chi nhánh ngoài phạm vi, người ngoài phạm vi) bị chặn.

### Kịch bản chấp nhận

1. **Given** Owner **When** tạo Kitchen với một chi nhánh và trạm `bar` **Then** 201, chi nhánh có trạm `bar`.
2. **Given** Manager A **When** tạo Kitchen ở chi nhánh A với trạm `kitchen` **Then** thành công.
3. **Given** Manager A **When** tạo Kitchen/Staff ở chi nhánh B (ngoài phạm vi), hoặc tạo Manager/Owner **Then** 403.
4. **Given** tạo Kitchen thiếu trạm, trạm lạ, nhiều chi nhánh, hoặc trạm cho chi nhánh không được giao **Then** 422 theo trường.
5. **Given** tạo Staff/Manager có kèm trạm **Then** 422 (trạm chỉ dành cho Kitchen).
6. **Given** Kitchen đã có trạm **When** Manager/Owner sửa trạm sang giá trị hợp lệ **Then** 200 và lưu; sửa tên không gửi trạm thì giữ nguyên trạm.
7. **Given** Owner đổi vai trò Staff sang Kitchen **When** không gửi trạm **Then** 422; kèm trạm hợp lệ và một chi nhánh **Then** thành công.
8. **Given** Owner đổi Kitchen sang Staff **Then** trạm bị xóa.
9. **Given** Manager A **When** đổi trạm cho Kitchen của chi nhánh B, hoặc đổi vai trò **Then** 403.
10. **Given** Kitchen đổi chi nhánh **When** không gửi trạm mới **Then** 422 (trạm gắn theo chi nhánh).
11. **Given** Staff/Kitchen/chưa đăng nhập **Then** 403/401.

### Trường hợp biên

- Kitchen cũ (từ A-07) chưa có trạm hoặc nhiều chi nhánh vẫn sửa tên/liên hệ được; quy tắc mới chỉ áp khi sửa vai trò/chi nhánh/trạm.
- Nhật ký tạo/sửa ghi cả trạm.

## Yêu cầu chức năng

- **FR-001**: Trạm hợp lệ: `kitchen` (Bếp), `bar` (Bar), `counter` (Quầy); giá trị khác → 422.
- **FR-002**: Kitchen PHẢI được giao đúng một chi nhánh và có trạm khi tạo.
- **FR-003**: Chỉ Kitchen có trạm; gửi trạm cho vai trò khác → 422; đổi sang vai trò khác Kitchen xóa trạm.
- **FR-004**: Owner và Manager (trong phạm vi) đổi được trạm của Kitchen; không gửi thì giữ nguyên.
- **FR-005**: Manager chỉ tạo Staff/Kitchen, chỉ giao chi nhánh mình, chỉ sửa người thuộc chi nhánh mình, không đổi vai trò; vi phạm → 403.
- **FR-006**: Đổi vai trò sang Kitchen hoặc đổi chi nhánh của Kitchen đòi hỏi trạm chỉ định rõ.
- **FR-007**: Thay đổi trạm được ghi nhật ký.
- **FR-008**: Lỗi theo quy ước chung (401/403/404/422).

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận có kiểm thử tự động và qua.
- **SC-002**: Manager không tạo/sửa được gì ngoài phạm vi trong mọi kiểm thử.
- **SC-003**: Mọi kiểm thử trước đó vẫn qua.

## Giả định

- Quyết định tự chọn: danh mục trạm Bếp/Bar/Quầy (nghiệp vụ mục 6), mã `kitchen`/`bar`/`counter`.
- Quyết định tự chọn: Kitchen một chi nhánh (nghiệp vụ mục 2); quy tắc áp khi tạo hoặc đổi vai trò/chi nhánh/trạm, không ép sửa dữ liệu cũ.
- Trạm gửi qua trường `stations`: mảng `{branch_id, station}`.

## Ngoài phạm vi

- Khóa/mở tài khoản, mật khẩu (A-09); màn hình nhân viên (A-10); lọc món theo trạm (K-01).
