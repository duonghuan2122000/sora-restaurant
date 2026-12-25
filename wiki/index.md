---
title: Index — Wiki Sora Restaurant
date: 2026-12-06
---

# Index

Catalog toàn bộ page trong wiki. Đọc page này trước khi trả lời câu hỏi (quy ước Query trong `CLAUDE.md`).

## Tổng quan
- [[tong-quan-du-an]] — `nghiep-vu/tong-quan-du-an.md` — mục tiêu, phạm vi MVP, quyết định đã chốt, cấu trúc repo

## Nghiệp vụ (`nghiep-vu/`)
- [[vai-tro-va-quyen]] — 5 vai trò (owner/manager/staff/kitchen/guest), phạm vi, được/không được làm
- [[luong-khach-goi-mon]] — quét QR → xem menu → chọn món → giỏ → gửi đơn → theo dõi → đóng bàn
- [[menu-va-da-chi-nhanh]] — danh mục, món, biến thể/tùy chọn, sửa giá, menu chung vs ghi đè chi nhánh
- [[mon-rieng-va-duyet]] — món riêng chi nhánh, vòng đời duyệt draft→pending→approved/rejected
- [[ban-va-qr]] — khu vực, bàn, token QR, đổi QR (D-06), chuyển/gộp bàn, sơ đồ bàn
- [[goi-nhan-vien]] — khách gọi nhân viên: loại yêu cầu, chặn trùng, chống spam, rate limit (G-01)
- [[xu-ly-don-va-kds]] — vòng đời trạng thái món, xác nhận đơn, màn hình bếp, đóng bàn
- [[quy-tac-nghiep-vu]] — BR-01…BR-17, tình huống biên
- [[mo-hinh-du-lieu]] — toàn bộ bảng dữ liệu, quan hệ, trạng thái triển khai thực tế
- [[bao-cao]] — doanh thu, top món, báo cáo hủy, thời gian phục vụ

## Công nghệ & kiến trúc (`cong-nghe/`)
- [[kien-truc-cong-nghe]] — stack (Laravel for Rust, MySQL, Vue3+shadcn-vue), lệnh vận hành, bảo mật, hiệu năng
- [[thoi-gian-thuc]] — Broadcasting + Reverb, các kênh (`branch.{id}.service`, `.kitchen` ủy quyền thật — RT-01; `.menu`, `session.{token}`, `user.{id}` còn kế hoạch; spike ủy quyền kênh private N-05)
- [[luu-tru-file]] — Garage/S3, cấu hình đã kiểm chứng (N-02), quy tắc ảnh công khai vs file riêng tư
- [[dang-nhap-va-phien]] — đăng nhập phone/email, provider `Accounts` lọc `active`, lỗi chung `invalid_credentials`, bcrypt (A-01); khóa tạm khi sai nhiều lần theo login+IP và IP (A-02); phía FE: store, guard, `/login` (A-03)
- [[api-nhan-vien]] — `GET/POST /users`, `PATCH /users/{user}`: Owner thấy mọi người, Manager trong phạm vi chi nhánh, tạo staff/kitchen (A-07), trạm bếp (A-08); khóa/mở tài khoản, đặt lại mật khẩu (A-09); màn danh sách FE (A-10) Form tạo/sửa, khóa, đặt lại mật khẩu trên FE (A-11).
- [[kiem-chi-nhanh]] — `require_branch` / `branch_access` / `branch_scope`: Owner mọi chi nhánh, người khác chỉ chi nhánh được giao (403), `GET /auth/branches/{branch}` (A-05)
- [[api-thuong-hieu]] — `GET /api/brand` công khai, `PUT /brand` chỉ Owner, validate tên/màu/URL, một bản ghi `brand_settings` (B-01; màn quản trị B-02)
- [[api-chi-nhanh]] — (kèm màn FE `/admin/branches`, B-04) `GET/POST/PUT /branches`: Owner tạo/sửa, Manager chỉ xem chi nhánh được giao, mã chi nhánh an toàn URL và duy nhất (B-03); tạm đóng/mở lại chi nhánh (B-08)
- [[gio-mo-cua]] — `is_open` / `next_open` / `status` theo giờ VN, ca qua nửa đêm, ngày nghỉ, định dạng JSON `opening_hours`/`holidays` (B-05)
- [[danh-muc-menu]] — bảng `categories` + API Owner `/menu/categories` (thêm/sửa/ẩn/xóa mềm, khung giờ HH:MM, 409 khi còn món) (C-01)
- [[api-khu-vuc]] — `/branches/{branch}/areas`: thêm/đổi tên/sắp xếp lại/xóa khu vực, Owner + Manager chi nhánh được giao, 409 khi còn bàn (D-01); màn FE `/admin/areas` (D-02)
- [[mon-an-menu]] — bảng `menu_items` (giá nguyên VNĐ, xóa mềm), `count_items` nối thật, xóa danh mục còn món 409 (C-03)
- [[kiem-vai-tro]] — middleware `require_roles(<nhóm>)` khai báo vai trò theo nhóm route, 401/403, nhóm OWNER/MANAGEMENT/SERVICE/KITCHEN/STAFF_ANY (A-04)
- [[nhom-tuy-chon]] — `option_groups`/`options`: CRUD Owner-only, không `branch_id`, xóa nhóm kéo theo xóa mềm lựa chọn (C-09); gắn nhóm vào món `item_option_groups` (C-11)
- [[kiem-thu-be]] — mẫu test hồi quy BE: giả lập hết hạn session (`app.travel`, T-01), đếm query chặn N+1 (`db::listen`, T-02), race condition bằng `tokio::join!` (T-04)
- [[quet-qr-mo-phien]] — `POST /api/customer/scan/{token}`: xác định bàn/chi nhánh chỉ qua token, mã lỗi riêng, tạo/tham gia phiên bàn (F-02); FE `/m/t/:token` + trang lỗi thân thiện (F-03)

## Lộ trình & trạng thái (`lo-trinh/`)
- [[lo-trinh-trien-khai]] — đợt/làn, mốc demo M1-M4, đường găng, giai đoạn 2/3
- [[trang-thai-code]] — ghi nhận thực tế `app/be`/`app/fe` (cập nhật thường xuyên)

## Prototype (`prototype/`)
- [[prototype-ui]] — đối chiếu UI/UX mẫu (`prototype/index.html` ở project root) với nghiệp vụ

## Nguồn đã ingest
| Nguồn | Ngày ingest | Ghi chú |
| --- | --- | --- |
| `docs/nghiep-vu.md` | 2026-12-05 | Nguồn thẩm quyền nghiệp vụ |
| `docs/lo-trinh.md` | 2026-12-05 | Nguồn thẩm quyền lộ trình |
| `docs/yeu-cau-phi-chuc-nang.md` | 2026-12-05 | Nguồn thẩm quyền công nghệ/phi chức năng |
| `prototype/index.html`, `prototype/README.md` | 2026-12-05 | Tham khảo UX/UI |
| `app/be/**` (scaffold) | 2026-12-05 | Trạng thái code backend |
| `.specify/specs/N-03/` | 2026-12-05 | Kết quả spike Reverb + queue (driver database, `--sleep=1`) |
| `app/fe/**` (scaffold) | 2026-12-05 | Trạng thái code frontend |
| `.specify/specs/A-01/` | 2026-12-05 | Đăng nhập / đăng xuất / me (spec, plan, research, tasks, evidence) |
| `.specify/specs/A-02/` | 2026-12-05 | Giới hạn số lần đăng nhập sai (spec, plan, research, tasks, evidence) |
| `.specify/specs/A-06/` | 2026-12-05 | Chọn chi nhánh làm việc FE: store, màn `/chon-chi-nhanh`, bộ chọn thanh trên (spec, plan, tasks, evidence) |
| `.specify/specs/A-03/` | 2026-12-05 | Màn đăng nhập FE, store phiên, guard route (spec, plan, tasks, evidence) |
| `.specify/specs/A-04/` | 2026-12-05 | Middleware kiểm vai trò (spec, plan, research, tasks, evidence) |
| `.specify/specs/A-07/` | 2026-12-05 | API danh sách / tạo / sửa nhân viên (spec, plan, research, contracts, tasks, evidence) |
| `.specify/specs/A-08/` | 2026-12-05 | Quy tắc Manager tạo nhân viên + gán trạm cho bếp (spec, plan, tasks, evidence) |
| `.specify/specs/A-09/` | 2026-12-05 | API khóa/mở tài khoản, đặt lại mật khẩu (spec, plan, research, contracts, tasks, evidence) |
| `.specify/specs/A-05/` | 2026-12-05 | Kiểm chi nhánh được giao (spec, plan, research, tasks, evidence) |
| `.specify/specs/C-03/` | 2026-12-05 | Món ăn menu chung: migration `menu_items` + nối đếm món (spec, plan, research, data-model, tasks, evidence) |
| `.specify/specs/C-01/` | 2026-12-05 | Danh mục menu: migration + API (spec, plan, research, data-model, contracts, tasks, evidence) |
| `.specify/specs/B-03/` | 2026-12-05 | API danh sách / tạo / sửa chi nhánh (spec, plan, tasks, evidence) |
| `.specify/specs/B-05/` | 2026-12-05 | Hàm is_open + giờ mở cửa tiếp theo (spec, plan, tasks, evidence) |
| `.specify/specs/B-07/` | 2026-12-06 | Cấu hình vận hành chi nhánh: tự gọi, tự xác nhận, ngưỡng cảnh báo bếp (wiki-note, evidence) |
| `.specify/specs/C-09/` | 2026-12-06 | Migration `option_groups`, `options` + API CRUD (wiki-note, evidence) |
| `.specify/specs/D-02/` | 2026-12-06 | Màn khu vực FE (wiki-note, evidence) |
| `.specify/specs/F-02/` | 2026-12-06 | API quét QR → mở/tham gia phiên bàn (wiki-note, contracts, evidence) |
| `.specify/specs/B-08/` | 2026-12-06 | API tạm đóng / mở lại chi nhánh (wiki-note, evidence) |
| `.specify/specs/D-06/` | 2026-12-06 | API đổi QR (thu hồi token) (wiki-note, evidence) |
| `.specify/specs/G-01/` | 2026-12-06 | Migration + API khách gọi nhân viên (wiki-note, evidence) |
| `.specify/specs/C-06/` | 2026-12-06 | Màn danh sách món menu chung FE (wiki-note, evidence) |
| `.specify/specs/D-05/` | 2026-12-06 | Màn bàn + hộp thoại tạo hàng loạt FE (wiki-note, evidence) |
| `.specify/specs/E-13/` | 2026-12-07 | Sửa race condition sửa giá riêng chi nhánh (wiki-note, evidence) |
| `.specify/specs/C-15/` | 2026-12-07 | Nhân bản món menu chung (wiki-note, evidence) |
| `.specify/specs/F-04/` | 2026-12-07 | Type + dữ liệu giả FE menu khách (wiki-note, evidence) |
| `.specify/specs/F-05/` | 2026-12-08 | Đầu trang menu khách FE (wiki-note, evidence) |
| `.specify/specs/D-07/` | 2026-12-08 | Tải QR PNG/SVG + đổi QR ở màn bàn (wiki-note, evidence) |
| `.specify/specs/E-04/` | 2026-12-08 | UI giá riêng chi nhánh (wiki-note, evidence) |
| `.specify/specs/F-06/` | 2026-12-09 | Thanh danh mục dính FE (wiki-note, evidence) |
| `.specify/specs/F-10/` | 2026-12-09 | Hàm giá dòng giỏ + khóa gộp dòng (wiki-note, evidence) |
| `.specify/specs/E-14/` | 2026-12-09 | Chống ghi audit trùng khi trở về giá chung (wiki-note, evidence) |
| `.specify/specs/F-07/` | 2026-12-09 | Thẻ món + danh sách món khách (wiki-note, evidence) |
| `.specify/specs/F-11/` | 2026-12-09 | Store giỏ hàng Pinia + localStorage (wiki-note, evidence) |
| `.specify/specs/R-01/` | 2026-12-09 | API doanh thu theo ngày của chi nhánh (wiki-note, evidence) |
| `.specify/specs/F-08/` | 2026-12-09 | Tìm món bỏ dấu ở menu khách (wiki-note, evidence) |
| `.specify/specs/F-12/` | 2026-12-09 | Màn giỏ hàng khách (wiki-note, evidence) |
| `.specify/specs/H-02/` | 2026-12-09 | Hàm kiểm tra và định giá giỏ ở server (wiki-note, evidence) |
| `.specify/specs/H-01/` | 2026-12-06 | Migration `order_batches`, `order_items` (wiki-note, evidence) |
| `.specify/specs/RT-01/` | 2026-12-06 | Ủy quyền kênh `branch.{id}.service`/`.kitchen` (wiki-note, evidence) |
| `.specify/specs/C-11/` | 2026-12-06 | Migration `item_option_groups` + API gắn/bỏ/sắp nhóm vào món (wiki-note, evidence) |
| `.specify/specs/E-05/` | 2026-12-06 | API Tạm hết theo chi nhánh, cột `sold_out` (wiki-note, evidence) |
| `.specify/specs/F-03/` | 2026-12-06 | FE khởi tạo phiên từ QR + trang lỗi (wiki-note, evidence) |
| `.specify/specs/R-00/` | 2026-12-07 | Seeder đơn mẫu nhiều ngày, nhiều chi nhánh (wiki-note, evidence) |
| `.specify/specs/Q-01/` | 2026-12-07 | Migration `price_history` + ghi khi đổi giá chung/chi nhánh (wiki-note, evidence) |
| `.specify/specs/P-01/` | 2026-12-07 | Migration `item_approvals`, cột `approval_status` (wiki-note, evidence) |
| `.specify/specs/F-09/` | 2026-12-09 | Bảng chi tiết món khách (wiki-note, evidence) |
| `.specify/specs/E-06/` | 2026-12-09 | Màn báo hết món nhanh (wiki-note, evidence) |
| `.specify/specs/RT-02/` | 2026-12-10 | Ủy quyền kênh `user.{id}` (wiki-note, evidence) |
| `.specify/specs/R-04/` | 2026-12-10 | API top món bán chạy / bán ế (wiki-note, evidence) |
| `.specify/specs/E-12/` | 2026-12-10 | Tự mở bán lại đầu ngày mai: cờ + job (wiki-note) |
| `.specify/specs/R-03/` | 2026-12-10 | Doanh thu theo tuần/tháng (wiki-note, evidence) |
| `.specify/specs/Q-04/` | 2026-12-10 | Màn xác nhận đổi giá chung BR-13 (wiki-note) |
| `.specify/specs/H-03/` | 2026-12-10 | Endpoint gửi lượt gọi (wiki-note, evidence) |
| `.specify/specs/R-05/` | 2026-12-10 | Màn top món (wiki-note, evidence) |
| `.specify/specs/Q-05/` | 2026-12-10 | API sửa giá hàng loạt + xem trước (wiki-note, evidence) |
| `.specify/specs/H-04/` | 2026-12-10 | Màn xác nhận gửi đơn (wiki-note, evidence) |
| `.specify/specs/H-05/` | 2026-12-11 | Xử lý lỗi hết món / đổi giá khi gửi (wiki-note, evidence) |
| `.specify/specs/C-12/` | 2026-12-12 | Nhóm tùy chọn trong form món (wiki-note) |
| `.specify/specs/S-09/` | 2026-12-12 | UI đóng bàn / mở lại (wiki-note) |
| `.specify/specs/S-01/` | 2026-12-12 | API lượt gọi chờ xác nhận (wiki-note) |
| `.specify/specs/G-02/` | 2026-12-12 | Nút gọi nhân viên (wiki-note) |
| `.specify/specs/F-13/` | 2026-12-14 | Ngoài giờ mở cửa / ngoài khung giờ món (wiki-note) |
| `.specify/specs/S-02/` | 2026-12-14 | Màn lượt chờ xác nhận (wiki-note) |
| `.specify/specs/S-07/` | 2026-12-14 | API đóng bàn (wiki-note) |
| `.specify/specs/S-08/` | 2026-12-14 | API mở lại phiên (wiki-note) |
| `.specify/specs/H-07/` | 2026-12-14 | Trang Đơn của bàn (wiki-note) |
| `.specify/specs/S-11/` | 2026-12-14 | Màn Chờ bưng (wiki-note) |
| `.specify/specs/S-12/` | 2026-12-14 | API sơ đồ bàn (wiki-note) |
| `.specify/specs/S-13/` | 2026-12-14 | Màn sơ đồ bàn (wiki-note) |
| `.specify/specs/H-09/` | 2026-12-14 | Trang Cảm ơn quý khách (wiki-note) |
| `.specify/specs/S-16/` | 2026-12-14 | API chuyển bàn (wiki-note) |
| `.specify/specs/S-17/` | 2026-12-14 | UI chuyển bàn (wiki-note) |
| `.specify/specs/D-08/` | 2026-12-14 | In hàng loạt standee A6 (wiki-note) |
| `.specify/specs/C-14/` | 2026-12-14 | Kéo thả sắp thứ tự danh mục/món (wiki-note) |
| `.specify/specs/S-18/` | 2026-12-14 | API gộp bàn (wiki-note) |
| `.specify/specs/RT-12/` | 2026-12-14 | Đồng bộ lại dữ liệu sau khi nối lại (wiki-note) |
| `.specify/specs/S-19/` | 2026-12-15 | UI gộp bàn (wiki-note) |
| `.specify/specs/S-20/` | 2026-12-15 | Job phiên mở quá lâu (wiki-note) |
| `.specify/specs/K-01/` | 2026-12-15 | API món cần làm theo trạm (wiki-note) |
| `.specify/specs/K-02/` | 2026-12-15 | Màn KDS thẻ theo lượt gọi (wiki-note) |
| `.specify/specs/S-03/` | 2026-12-15 | API sửa lượt gọi trước khi xác nhận (wiki-note) |
| `.specify/specs/S-14/` | 2026-12-15 | Mở bàn thủ công (wiki-note) |
| `.specify/specs/S-04/` | 2026-12-15 | UI sửa lượt gọi (wiki-note) |
| `.specify/specs/K-03/` | 2026-12-15 | API chuyển món sang Sẵn sàng và hoàn tác (wiki-note) |
| `.specify/specs/K-06/` | 2026-12-15 | Chế độ gộp món trên KDS (wiki-note) |
| `.specify/specs/R-08/` | 2026-12-10 | Xuất CSV doanh thu (wiki-note, evidence) |
| `.specify/specs/Q-06/` | 2026-12-10 | Màn sửa giá hàng loạt + xem trước (wiki-note) |
| `.specify/specs/Q-03/` | 2026-12-10 | API đổi giá chung giữ/đè giá riêng (spec, plan, tasks, wiki-note, evidence) |
| `.specify/specs/R-02/` | 2026-12-09 | Màn doanh thu theo ngày (wiki-note, evidence) |
| `.specify/specs/B-10/` | 2026-12-19 | Bằng chứng UI màn thương hiệu trên BE thật (wiki-note, evidence, lỗi L1–L4) |
| `.specify/specs/C-08/` | 2026-12-19 | Gắn ảnh vào món — cột `image_url` + form (wiki-note, evidence) |
| `.specify/specs/B-11/` | 2026-12-19 | URL ảnh công khai Garage + CORS bucket, xác minh Docker/trình duyệt (wiki-note, evidence) |
| `.specify/specs/C-16/` | 2026-12-19 | Áp dụng món mới cho tất cả/một số chi nhánh (wiki-note, evidence) |
| `.specify/specs/D-09/` | 2026-12-19 | QR chung chi nhánh chỉ xem menu (wiki-note, evidence) |
| `.specify/specs/E-09/` | 2026-12-19 | Khung giờ bán riêng chi nhánh: API + UI (wiki-note, evidence) |
| `.specify/specs/H-08/` | 2026-12-19 | Khách tự hủy món Chờ xác nhận: API + nút (wiki-note, evidence) |
| `.specify/specs/S-05/` | 2026-12-19 | API hủy món phía nhân viên (wiki-note, evidence) |
| `.specify/specs/S-06/` | 2026-12-19 | UI hủy món + chọn lý do (wiki-note, evidence) |
| `.specify/specs/S-10/` | 2026-12-19 | API Chờ bưng + đánh dấu Đã phục vụ (wiki-note, evidence) |
| `.specify/specs/S-15/` | 2026-12-19 | Thêm món hộ khách dùng menu + giỏ của khách (wiki-note, evidence) |
| `.specify/specs/K-04/` | 2026-12-19 | Chuyển trạng thái món/thẻ + Hoàn tác 10 giây trên KDS (wiki-note, evidence) |
| `.specify/specs/K-05/` | 2026-12-19 | Thẻ KDS quá ngưỡng đổi màu (wiki-note, evidence) |
| `.specify/specs/G-03/` | 2026-12-19 | API + UI nhân viên xử lý yêu cầu gọi nhân viên (wiki-note, evidence) |
| `.specify/specs/RT-04/` | 2026-12-19 | Sự kiện lượt gọi mới → màn nhân viên (wiki-note, evidence) |
| `.specify/specs/RT-05/` | 2026-12-19 | Sự kiện đã xác nhận / hủy món → KDS (wiki-note, evidence) |
| `.specify/specs/RT-06/` | 2026-12-19 | Kênh `session.{token}`: trạng thái món (wiki-note, evidence) |
| `.specify/specs/RT-07/` | 2026-12-19 | Kênh phiên: đóng/chuyển bàn (wiki-note, evidence) |
| `.specify/specs/R-06/` | 2026-12-19 | Báo cáo hủy món (wiki-note, evidence) |
| `.specify/specs/P-02/` | 2026-12-19 | API món riêng chi nhánh (wiki-note, evidence) |
| `.specify/specs/R-07/` | 2026-12-20 | Báo cáo thời gian phục vụ (wiki-note, evidence) |
| `.specify/specs/P-04/` | 2026-12-20 | API duyệt món riêng (wiki-note, evidence) |
| `.specify/specs/RT-09/` | 2026-12-21 | Âm thanh khi có lượt gọi mới (wiki-note) |
| `.specify/specs/P-05/` | 2026-12-21 | Màn Owner duyệt món chờ duyệt (wiki-note) |
| `.specify/specs/R-09/` | 2026-12-21 | Doanh thu toàn chuỗi (wiki-note) |
| `.specify/specs/RT-11/` | 2026-12-22 | Sự kiện gọi nhân viên + món sẵn sàng (wiki-note, evidence) |
| `.specify/specs/P-06/` | 2026-12-22 | Test món riêng đã duyệt ở menu khách (wiki-note, evidence) |
| `.specify/specs/P-03/` | 2026-12-22 | Màn món riêng của chi nhánh (wiki-note, evidence) |
| `.specify/specs/RT-10/` | 2026-12-24 | Nhắc lượt gọi chờ quá 3 phút (wiki-note, evidence) |
| `.specify/specs/R-10/` | 2026-12-24 | So sánh chi nhánh cạnh nhau (wiki-note, evidence) |
| `.specify/specs/P-08/` | 2026-12-24 | Thông báo món chờ duyệt / kết quả duyệt (wiki-note, evidence) |
| `.specify/specs/Q-07/` | 2026-12-25 | API đọc lịch sử giá của món (spec, plan, tasks, evidence) |
| `.specify/specs/P-07/` | 2026-12-25 | Sửa món đã duyệt lưu bản đề xuất (wiki-note, evidence) |
| `.specify/specs/T-01/` | 2026-12-25 | Test phiên đăng nhập hết hạn (spec, plan, tasks, evidence) |
| `.specify/specs/T-02/` | 2026-12-25 | Test chặn N+1 báo cáo tổng hợp toàn chuỗi (spec, plan, tasks, evidence) |
| `.specify/specs/T-04/` | 2026-12-25 | Test concurrency hủy món (spec, plan, tasks, evidence) |
