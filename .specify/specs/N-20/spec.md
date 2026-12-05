# Đặc tả tính năng: CI frontend

**Mã PBI**: N-20
**Hạng mục lộ trình**: N-20
**Ngày tạo**: 2026-12-05
**Trạng thái**: Hoàn thành

## Mô tả tổng quan

Mỗi pull request đụng tới frontend phải được kiểm tra tự động: lint, build (gồm kiểm tra kiểu) và test đơn vị. Kết quả hiển thị trên PR để người review biết thay đổi có làm hỏng frontend hay không.

## Kịch bản & luồng người dùng

### Luồng chính
Given lập trình viên mở PR có sửa mã frontend, When PR được tạo/cập nhật, Then quy trình CI chạy lint, build, test và báo đạt/không đạt trên PR.

### Kịch bản chấp nhận
1. PR hợp lệ: cả ba bước qua, PR hiện trạng thái xanh.
2. PR có lỗi lint/kiểu/test: bước tương ứng lỗi, PR hiện trạng thái đỏ.
3. PR chỉ sửa backend/docs: CI frontend không chạy.

### Trường hợp biên
- Push mới lên cùng PR hủy lượt chạy cũ.
- Lint trên CI không tự sửa file (chỉ báo lỗi).

## Yêu cầu chức năng

- **FR-001**: CI PHẢI chạy trên mỗi PR có thay đổi trong thư mục frontend hoặc file cấu hình CI này.
- **FR-002**: CI PHẢI chạy lint, build kèm kiểm tra kiểu, và test đơn vị; bước nào lỗi thì CI không đạt.
- **FR-003**: Lint trên CI PHẢI chỉ kiểm tra, không sửa mã.
- **FR-004**: CI PHẢI cài phụ thuộc đúng theo lockfile và tận dụng bộ nhớ đệm.

## Tiêu chí thành công

- **SC-001**: Mọi PR đụng frontend đều có kết quả CI trước khi merge.
- **SC-002**: Lệnh kiểm tra giống lệnh người phát triển chạy cục bộ nên kết quả khớp nhau.

## Giả định

- Dùng GitHub Actions; phiên bản Node theo `engines` của frontend.
- Bắt buộc CI đạt mới merge (branch protection) cấu hình ở GitHub, ngoài phạm vi.

## Ngoài phạm vi

- CI backend (N-19), triển khai/deploy, đo độ phủ test.
