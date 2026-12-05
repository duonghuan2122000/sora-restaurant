# Đặc tả tính năng: CI backend

**Mã PBI**: N-19
**Hạng mục lộ trình**: N-19
**Ngày tạo**: 2026-12-05
**Trạng thái**: Hoàn thành (chờ chạy lần đầu trên GitHub)

## Mô tả tổng quan
Mỗi pull request chạm vào backend tự động kiểm tra định dạng, lint và chạy toàn bộ test trên MySQL thật, để lỗi bị chặn trước khi merge.

## Kịch bản
- Lập trình viên mở PR có thay đổi ở backend: kiểm tra tự chạy và báo đạt/không đạt.
- PR chỉ sửa tài liệu hoặc frontend: không tốn thời gian chạy CI backend.
- Đẩy thêm commit lên cùng PR: lần chạy cũ bị hủy.

## Yêu cầu chức năng
- **FR-001**: Kiểm tra PHẢI chạy trên mỗi PR có thay đổi backend và khi đẩy lên nhánh chính.
- **FR-002**: Kiểm tra PHẢI gồm: định dạng mã, lint (cảnh báo coi là lỗi), toàn bộ test.
- **FR-003**: Test PHẢI chạy trên MySQL thật, mỗi test một DB sạch (theo N-06).
- **FR-004**: Bước nào lỗi PHẢI làm PR báo không đạt.

## Tiêu chí thành công
- **SC-001**: 100% PR có thay đổi backend đều được kiểm tra tự động.
- **SC-002**: Kết quả có sau tối đa 30 phút kể từ khi đẩy commit.

## Giả định
- Chạy trên GitHub Actions; repo có `.github/workflows` ở gốc (GitHub chỉ đọc workflow ở gốc repo).
- Không cần bí mật nào: DB test là dịch vụ tạm của lần chạy.

## Ngoài phạm vi
- CI frontend, triển khai (deploy), chặn merge bằng branch protection (cấu hình trên GitHub).
