# Lộ trình triển khai — Sora Restaurant

Cập nhật: 05/12/2026 · Đi kèm [nghiệp vụ](nghiep-vu.md) và [yêu cầu phi chức năng](yeu-cau-phi-chuc-nang.md)

Tài liệu này chia lộ trình ở mục 9 của file nghiệp vụ thành các **hạng mục dưới 4 giờ** để nhiều người (hoặc nhiều phiên Claude) làm song song mà ít giẫm chân nhau. Nghiệp vụ chi tiết vẫn lấy theo `nghiep-vu.md`; ở đây chỉ ghi phạm vi, ước lượng, phụ thuộc và tiêu chí xong.

## 1. Nguyên tắc chia việc

- **Dưới 4 giờ**: mỗi hạng mục ước lượng 1–3 giờ (cột "Giờ"), đã gồm viết test và tự kiểm tra; phần dư dành cho review và sửa. Bắt tay vào làm mà thấy sẽ vượt 4 giờ → dừng lại, tách tiếp thành `X-nna`, `X-nnb` và cập nhật file này.
- **Một hạng mục = một PR nhỏ**: hoặc một nhóm endpoint (BE), hoặc một màn/một phần màn (FE), hoặc một migration + model. BE và FE của cùng tính năng là hai hạng mục riêng để hai người làm song song.
- **Hợp đồng API đi trước**: hạng mục BE nào cũng chốt kiểu dữ liệu trong `app/fe/src/types/` ngay ở PR đầu tiên (hoặc trong mô tả hạng mục). FE làm trước bằng dữ liệu giả khi phụ thuộc ghi `(hđ)` — chỉ cần hợp đồng, chưa cần BE xong.
- **Mỗi làn sở hữu bảng riêng**: migration của bảng nào chỉ làn sở hữu bảng đó viết. Làn khác cần thêm cột thì tạo hạng mục trong làn sở hữu.
- **Spike có hạn giờ**: hết 3 giờ thì dừng, ghi kết luận (kể cả "chưa chạy được, vì sao") vào `yeu-cau-phi-chuc-nang.md` mục 7.
- **Chỉ bắt đầu khi phụ thuộc đã merge** (hoặc có hợp đồng, nếu ghi `(hđ)`).
- **Đánh dấu trạng thái ngay trong ô Mã**: `🚧 N-01` khi bắt đầu làm, `✅ N-01` khi đã merge và mọi kiểm tra đều qua. Lệnh `/sora-new-feature` đọc các dấu này để tự chọn hạng mục kế tiếp (hạng mục đầu tiên chưa đánh dấu có mọi phụ thuộc đã `✅`; phụ thuộc `(hđ)` chỉ cần `🚧`).

### Điểm hay xung đột khi làm song song

| Chỗ | Cách tránh |
| --- | --- |
| `app/be/src/routes/api.rs` | Mỗi làn một module route riêng (`src/routes/api/menu.rs`, `.../orders.rs`…); `api.rs` chỉ gọi các hàm đó — đã làm ở N-07 (mỗi làn một module rỗng: accounts, brand, menu, tables, overrides, customer, orders, service, kds, calls, realtime, reports, pricing, approvals) |
| `database/migrations/` | Tên file có tiền tố thời gian; chỉ thêm file mới, không sửa migration đã merge |
| `app/fe/src/router/index.ts` | Mỗi bề mặt (khách / quản trị / KDS) một file route con — làm ở N-15 |
| Seeder | Mỗi làn một seeder riêng, seeder tổng chỉ gọi lần lượt |
| `app/fe/src/types/` | Mỗi làn một file type (`menu.ts`, `order.ts`…) |

### Định nghĩa "xong" (áp dụng mọi hạng mục)

- Đúng nghiệp vụ và quy tắc BR liên quan trong `nghiep-vu.md`; phân quyền kiểm tra ở server theo vai trò và chi nhánh.
- Có test: BE (`cargo test`) cho endpoint và quy tắc; FE (`npm run test:unit`) cho logic tính toán/store.
- Qua `cargo fmt --check`, `cargo clippy --all-targets`, `npm run build`, `npm run lint`.
- Màn hình dùng được ở ~390 px, ~820 px, ≥ 1280 px.
- Thao tác cần nhật ký (sửa giá, hủy món, đóng bàn, duyệt món) đã ghi `audit_logs`.

## 2. Tổng quan theo đợt

Mỗi đợt có nhiều **làn** chạy song song. Đợt chỉ để định hướng: một hạng mục bắt đầu được ngay khi phụ thuộc của nó xong, không cần chờ cả đợt trước.

```mermaid
flowchart LR
    N[Đợt 0<br/>Nền tảng] --> A[Làn A<br/>Tài khoản]
    N --> B[Làn B<br/>Thương hiệu & chi nhánh]
    A --> C[Làn C<br/>Menu chung]
    B --> D[Làn D<br/>Bàn & QR]
    B --> E[Làn E<br/>Ghi đè chi nhánh]
    C --> E
    D --> F[Làn F<br/>Khách xem menu & giỏ]
    E --> F
    F --> H[Làn H<br/>Gửi đơn & đơn của bàn]
    H --> S[Làn S<br/>Nhân viên phục vụ]
    H --> K[Làn K<br/>Bếp - KDS]
    F --> G[Làn G<br/>Gọi nhân viên]
    N --> RT[Làn RT<br/>Thời gian thực]
    RT --> S
    RT --> K
    C --> P[Làn P<br/>Món riêng chi nhánh]
    E --> Q[Làn Q<br/>Lịch sử & sửa giá hàng loạt]
    S --> R[Làn R<br/>Báo cáo]
```

| Mốc | Hạng mục cần xong | Demo được |
| --- | --- | --- |
| **M1 — Menu số** | Đợt 0; A-01…A-05; B-03…B-06; C-01…C-12; D-01…D-07; E-01…E-06, E-10, E-11; F-01…F-12 | Quét QR thật → xem menu đúng chi nhánh, đúng giá, cho món vào giỏ |
| **M2 — Gọi món trọn vòng** | H-01…H-07; S-01, S-02, S-07, S-09…S-11; K-01…K-04; RT-01, RT-03…RT-06 | Khách gửi đơn → nhân viên xác nhận → bếp làm → phục vụ → đóng bàn, cập nhật tức thời |
| **M3 — Vận hành đủ (MVP)** | Mọi hạng mục còn lại của đợt 0–3, R-00…R-03 | Chạy thử thật tại 1 chi nhánh |
| **M4 — Chuỗi** | Đợt 4 còn lại (làn P, Q, R) | Nhiều chi nhánh, Owner duyệt món, so sánh chi nhánh |

**Đường găng tới M2** (chuỗi dài nhất, nên ưu tiên người làm): N-09 → A-01 → A-04 → A-05 → C-01 → C-03 → C-04 → E-01 → E-03 → E-10 → E-11 → H-02 → H-03 → S-01 → K-01 → K-03. Các hạng mục ngoài chuỗi này làm song song được.

## 3. Đợt 0 — Nền tảng

Phần lớn độc lập với nhau, làn nào cũng bắt đầu được ngay.

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ N-01 | Spike xác thực cho frontend tách riêng (cookie session hay token) | BE+FE | 3 | — | Kết luận ghi vào docs; gọi được 1 API cần đăng nhập từ Vue |
| ✅ N-02 | Spike Garage: URL tải lên tạm, URL công khai, URL tạm 5 phút | BE | 3 | — | Cả ba chạy được với Garage; ghi cấu hình vào docs |
| ✅ N-03 | Spike Reverb tự host + queue worker, chốt driver queue | BE | 3 | — | Phát 1 sự kiện từ API tới Reverb; ghi cách chạy |
| ✅ N-04 | Spike Echo trên Vue nhận sự kiện | FE | 2 | N-03 | Trang Vue nhận sự kiện của N-03; ghi lại cấu hình client |
| ✅ N-05 | Spike `POST /broadcasting/auth` với cách xác thực đã chốt | BE+FE | 2 | N-01, N-04 | Kênh private nghe được khi đăng nhập, bị từ chối khi chưa |
| ✅ N-06 | MySQL cho test, bật `.refresh_database()` | BE | 2 | — | `cargo test` chạy trên DB sạch, có hướng dẫn trong CLAUDE.md |
| ✅ N-07 | Tách `routes/api` thành module theo làn | BE | 1 | — | `route:list` không đổi; có module rỗng cho từng làn |
| ✅ N-08 | Migration `brand_settings`, `branches` | BE | 2 | N-06 | Đúng cột mục 8; `auto_confirm` mặc định false |
| ✅ N-09 | Migration `users`, `user_branches` | BE | 2 | N-08 | role enum, unique phone/email |
| ✅ N-10 | Migration `audit_logs` + hàm dùng chung ghi nhật ký | BE | 3 | N-08, N-09 | Hàm nhận user, chi nhánh, before/after; có test |
| ✅ N-11 | Seeder mẫu: 1 thương hiệu, 2 chi nhánh, 1 người mỗi vai trò | BE | 2 | N-09 | `migrate` + seed chạy một lệnh |
| ✅ N-12 | Quy ước lỗi JSON ở BE (mã lỗi, thông báo tiếng Việt, lỗi theo trường) | BE | 2 | — | Có kiểu lỗi dùng chung + test; mô tả trong docs |
| ✅ N-13 | `api.ts` đọc lỗi theo quy ước + hiện lỗi theo trường trên form | FE | 2 | N-12 (hđ) | Test unit cho phần đọc lỗi |
| ✅ N-14 | Định dạng tiền VNĐ, giờ, ngày dùng chung (FE) | FE | 1 | — | `formatVnd(45000)` → "45.000 đ"; test unit |
| ✅ N-15 | Router tách file theo bề mặt + chế độ sáng/tối | FE | 2 | — | `/m/...`, `/admin`, `/kds` mỗi nhánh một file |
| ✅ N-16 | Layout khách (theo prototype) | FE | 2 | N-15 | Đầu trang, vùng nội dung, thanh dưới; đẹp ở 390 px |
| ✅ N-17 | Layout quản trị: thanh bên/thanh trên, thu gọn trên điện thoại | FE | 3 | N-15 | Dùng được ở 390 / 820 / 1280 px |
| ✅ N-18 | Layout KDS toàn màn hình | FE | 1 | N-15 | Chữ lớn, nền tối |
| ✅ N-19 | CI backend: fmt, clippy, test với MySQL | BE | 2 | N-06 | Chạy trên mỗi PR |
| ✅ N-20 | CI frontend: build, lint, test | FE | 1 | — | Chạy trên mỗi PR |
| ✅ N-21 | API cấp URL tải ảnh lên + xác nhận ảnh (loại, ≤ 5 MB) | BE | 3 | N-02 | Từ chối file sai loại/quá cỡ; trả đường dẫn ảnh |
| ✅ N-22 | Nén ảnh về WebP ≤ 300 KB, cắt vuông | BE | 3 | N-21 | Test với ảnh mẫu lớn |
| ✅ N-23 | Component tải ảnh dùng chung (chọn, xem trước, tiến độ) | FE | 3 | N-21 (hđ) | Dùng được cho logo, ảnh bìa, ảnh món |

## 4. Đợt 1 — Dữ liệu gốc (MVP)

### Làn A — Tài khoản & phân quyền · Bảng: `users`, `user_branches`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ A-01 | API đăng nhập / đăng xuất / thông tin người đang đăng nhập | BE | 3 | N-01, N-09 | Mật khẩu băm argon2/bcrypt; tài khoản `active=false` không vào được |
| ✅ A-02 | Giới hạn số lần đăng nhập sai | BE | 2 | A-01 | Khóa tạm theo IP + tài khoản; có test |
| ✅ A-03 | Màn đăng nhập + store phiên đăng nhập + chặn route cần đăng nhập | FE | 3 | A-01 (hđ), N-17 | Đăng xuất xóa sạch store |
| ✅ A-04 | Middleware kiểm vai trò | BE | 2 | A-01 | Khai báo vai trò được phép theo nhóm route |
| ✅ A-05 | Helper kiểm chi nhánh được giao | BE | 3 | A-04 | Test: staff chi nhánh A đọc dữ liệu chi nhánh B → 403 |
| ✅ A-06 | Chọn chi nhánh làm việc khi được giao nhiều | FE | 2 | A-03 | Chọn sau đăng nhập, đổi được trên thanh trên |
| ✅ A-07 | API danh sách / tạo / sửa nhân viên | BE | 3 | A-05 | Owner thấy mọi người, Manager chỉ người của chi nhánh mình |
| ✅ A-08 | Quy tắc Manager chỉ tạo staff/kitchen chi nhánh mình; gán trạm cho bếp | BE | 2 | A-07 | Test các trường hợp bị chặn |
| ✅ A-09 | API khóa/mở tài khoản, đặt lại mật khẩu | BE | 2 | A-07 | Ghi nhật ký |
| ✅ A-10 | Màn danh sách nhân viên (lọc vai trò, chi nhánh) | FE | 3 | A-07 (hđ), N-17 | Owner/Manager lọc được theo vai trò, chi nhánh (thêm trạng thái, tìm kiếm); staff/kitchen không vào được |
| ✅ A-11 | Form tạo/sửa nhân viên, khóa, đặt lại mật khẩu | FE | 3 | A-10 | Lỗi theo trường hiện đúng chỗ |
| ✅ A-12 | Thu hồi phiên đăng nhập đang mở khi khóa tài khoản hoặc đặt lại mật khẩu (đóng FR-003 của A-09) | BE | 2 | A-09 | Khóa hoặc đặt lại mật khẩu → mọi phiên đang mở của người đó bị đăng xuất ở yêu cầu kế tiếp, kể cả phiên đã đăng nhập từ trước; có test; phiên của người khác không bị ảnh hưởng |
| ✅ A-13 | Chốt ngưỡng khóa đăng nhập sai và đưa bộ đếm sang kho dùng chung | BE | 2 | A-02 | Chủ dự án xác nhận ngưỡng hiện tại (5 lần / tài khoản + IP, 20 lần / IP, trong 15 phút) hoặc đổi, rồi ghi vào `yeu-cau-phi-chuc-nang.md`; bộ đếm không mất khi khởi động lại và dùng chung giữa nhiều tiến trình (database hoặc redis, không còn `CACHE_STORE=memory`); có test |
| ✅ A-14 | Chụp bằng chứng giao diện trên backend thật: màn chọn chi nhánh và bộ chọn chi nhánh trên thanh trên (A-06) | FE | 1 | A-06, A-07 | Ảnh ở 390 / 820 / 1280 px cho `/chon-chi-nhanh` và `BranchSwitcher` (admin + KDS) với tài khoản được giao nhiều chi nhánh từ seeder, lưu ở `.specify/specs/A-06/evidence/`; ghi lỗi nếu có |
| A-15 | (nice-to-have, để sau) Giảm khoảng hở đọc-rồi-ghi ở giới hạn đăng nhập sai | BE | 1 | A-13 | `rate_limit::check` rồi `rate_limit::hit` có khoảng hở nhỏ khi nhiều request sai cùng IP gửi song song; chỉ làm nếu thực tế gặp tấn công dò mật khẩu, không ưu tiên ở quy mô hiện tại (phát hiện ở audit 2026-12-07) |

### Làn B — Thương hiệu & chi nhánh · Bảng: `brand_settings`, `branches`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ B-01 | API đọc/sửa thông tin thương hiệu | BE | 2 | N-08, A-04 | Chỉ Owner sửa; đọc công khai cho trang khách |
| ✅ B-02 | Màn thông tin thương hiệu (tên, màu, logo, ảnh bìa) | FE | 3 | B-01 (hđ), N-23 | Owner xem/sửa 4 trường, lỗi theo ô; vai trò khác không vào được |
| ✅ B-03 | API danh sách / tạo / sửa chi nhánh | BE | 3 | N-08, A-05 | Mã chi nhánh duy nhất, dạng an toàn cho URL |
| ✅ B-04 | Màn danh sách + form chi nhánh | FE | 3 | B-03 (hđ), N-17 | |
| ✅ B-05 | Hàm `is_open(branch, at)` + "giờ mở cửa tiếp theo" | BE | 3 | N-08 | Test giờ VN, qua nửa đêm, ngày nghỉ (BR-07) |
| ✅ B-06 | Giờ mở cửa theo thứ + ngày nghỉ: API và form | BE+FE | 3 | B-03, B-05 | |
| ✅ B-07 | Cấu hình chi nhánh: cho khách tự gọi, tự xác nhận, ngưỡng cảnh báo bếp | BE+FE | 2 | B-03 | |
| ✅ B-08 | API tạm đóng / mở lại chi nhánh | BE | 2 | B-03, F-01 | Chặn khi còn phiên mở (BR-16); ghi nhật ký |
| ✅ B-09 | Nút tạm đóng + trang QR "tạm nghỉ" cho khách | FE | 2 | B-08, F-03 | |
| ✅ B-10 | Chụp bằng chứng giao diện trên backend thật cho màn thương hiệu (B-02) | FE | 1 | B-02, B-01 | Ảnh `/admin/brand` ở 390 / 820 / 1280 px với Owner từ seeder (xem, sửa, lỗi theo ô, tải logo/ảnh bìa thật), lưu ở `.specify/specs/B-02/evidence/`; vai trò khác không thấy mục "Thương hiệu"; ghi lỗi nếu có |
| ✅ B-11 | Sửa lỗi tải logo/ảnh bìa không lên khi chạy docker: URL ký dùng host `garage:3900` mà trình duyệt không truy cập được; kiểm tra thêm CORS bucket và URL hiển thị ảnh | BE | 2 | B-02, N-23 | Tải logo ở `/admin/brand` lên Garage thành công từ trình duyệt và hiển thị lại được; địa chỉ công khai tách khỏi địa chỉ nội bộ của BE; ghi chú lỗi ở `.specify/specs/B-11/evidence/loi-phat-hien.md` |

### Làn C — Menu chung · Bảng: `categories`, `menu_items`, `option_groups`, `options`, `item_option_groups`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ C-01 | Migration `categories` + API thêm/sửa/ẩn/xóa, khung giờ | BE | 3 | A-05 | Không xóa danh mục còn món |
| ✅ C-02 | Màn danh mục | FE | 3 | C-01 (hđ), N-17 | |
| ✅ C-03 | Migration `menu_items` + model | BE | 2 | C-01 | Xóa mềm `deleted_at`; tiền là số nguyên; **nối hàm đếm món của danh mục (`count_items` ở C-01, đang trả 0) vào bảng món thật** và thêm test tích hợp: xóa danh mục còn món → 409 `category_not_empty` |
| ✅ C-04 | API tạo/sửa món + validate | BE | 3 | C-03 | Theo bảng 4.2: tên 1–80 không trùng trong danh mục, giá ≥ 0 làm tròn, giá gốc > giá bán, mô tả ≤ 300 |
| ✅ C-05 | API danh sách món (lọc), xóa mềm, đổi trạng thái | BE | 2 | C-03 | Món xóa mềm vẫn đọc được từ đơn cũ |
| ✅ C-06 | Màn danh sách món (lọc danh mục, trạng thái, tìm) | FE | 3 | C-05 (hđ) | |
| ✅ C-07 | Form món: tên, danh mục, giá, giá gốc, mô tả, nhãn, trạm, trạng thái, khung giờ | FE | 3 | C-04 (hđ) | |
| ✅ C-08 | Gắn ảnh vào món (form + lưu) | BE+FE | 2 | C-07, N-23 | |
| ✅ C-09 | Migration `option_groups`, `options` + API | BE | 3 | A-05 | min/max chọn, giá cộng thêm, hết lựa chọn |
| ✅ C-10 | Màn nhóm tùy chọn và lựa chọn | FE | 3 | C-09 (hđ) | |
| ✅ C-11 | Migration `item_option_groups` + API gắn/bỏ/sắp nhóm vào món | BE | 2 | C-03, C-09 | |
| ✅ C-12 | Phần gắn nhóm tùy chọn trong form món | FE | 2 | C-07, C-11 (hđ) | |
| ✅ C-13 | API sắp thứ tự danh mục và món | BE | 1 | C-03 | |
| ✅ C-14 | Kéo thả sắp thứ tự (dùng được bằng cảm ứng) | FE | 3 | C-02, C-06, C-13 (hđ) | |
| ✅ C-15 | Nhân bản món (cả nhóm tùy chọn) | BE+FE | 2 | C-11 | Tên thêm "(bản sao)" |
| ✅ C-16 | Áp dụng món mới cho tất cả hoặc một số chi nhánh | BE+FE | 3 | C-04, E-01 | Mặc định tất cả |

### Làn D — Khu vực, bàn & QR · Bảng: `areas`, `tables`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ D-01 | Migration `areas` + API | BE | 2 | N-08, A-05 | Theo chi nhánh, có thứ tự |
| ✅ D-02 | Màn khu vực | FE | 2 | D-01 (hđ), N-17 | |
| ✅ D-03 | Migration `tables` + API CRUD + sinh token | BE | 3 | D-01 | Token ngẫu nhiên ≥ 12 ký tự, unique; tên không trùng trong chi nhánh |
| ✅ D-04 | API tạo bàn hàng loạt (B01–B20) | BE | 2 | D-03 | Báo rõ tên trùng |
| ✅ D-05 | Màn bàn + hộp thoại tạo hàng loạt | FE | 3 | D-03 (hđ), D-04 (hđ) | |
| ✅ D-06 | API đổi QR (thu hồi token) | BE | 2 | D-03, N-10 | Token cũ hết hiệu lực ngay; ghi nhật ký |
| ✅ D-07 | Tải QR PNG/SVG từng bàn + nút đổi QR | FE | 2 | D-05, D-06 (hđ) | URL `/m/<mã-chi-nhánh>/<token-bàn>` |
| ✅ D-08 | PDF in hàng loạt mẫu standee A6 | BE hoặc FE | 3 | D-07, B-01 | Logo, tên chi nhánh, tên bàn, dòng hướng dẫn |
| ✅ D-09 | QR chung chi nhánh (chỉ xem menu) | BE+FE | 2 | D-07, F-03 | Không có nút gọi món |

## 5. Đợt 2 — Menu theo chi nhánh & trang khách (MVP)

### Làn E — Ghi đè theo chi nhánh · Bảng: `branch_item_overrides`, `branch_option_overrides`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ E-01 | Migration `branch_item_overrides` + API bật/tắt bán món tại chi nhánh | BE | 3 | C-03, B-03 | Owner mọi chi nhánh, Manager chi nhánh mình |
| ✅ E-02 | Màn "Menu tại chi nhánh" với công tắc bật/tắt | FE | 3 | E-01 (hđ), C-06 | |
| ✅ E-03 | API giá riêng + "Trở về giá chung" | BE | 2 | E-01, N-10 | Ghi nhật ký |
| ✅ E-04 | UI giá riêng + đánh dấu chi nhánh đang dùng giá riêng | FE | 3 | E-02, E-03 (hđ) | |
| ✅ E-05 | API trạng thái Tạm hết theo chi nhánh | BE | 2 | E-01 | Staff, kitchen được gọi |
| ✅ E-06 | Màn báo hết món nhanh (công tắc Đang bán / Tạm hết) | FE | 3 | E-05 (hđ) | Dùng nhanh trên điện thoại |
| ✅ E-07 | Migration `branch_option_overrides` + API hết tùy chọn | BE | 2 | C-09, E-01 | |
| ✅ E-08 | Hết tùy chọn trong màn báo hết món | FE | 2 | E-06, E-07 (hđ) | |
| ✅ E-09 | Khung giờ bán riêng chi nhánh: API + UI | BE+FE | 3 | E-02 | |
| ✅ E-10 | Truy vấn menu hiệu lực của chi nhánh | BE | 3 | E-03, E-05, C-11 | Giá = `COALESCE(override.price, price)`; bỏ món tắt/ẩn; test nhiều trường hợp |
| ✅ E-11 | Endpoint menu khách + cache theo chi nhánh + xóa cache khi đổi | BE | 3 | E-10 | Hợp đồng type `menu.ts` chốt ở đây |
| ✅ E-12 | "Tự mở bán lại đầu ngày mai": cờ + job | BE+FE | 3 | E-05 | Chạy theo giờ VN, có test |
| ✅ E-13 | Sửa race condition khi 2 người cùng sửa giá riêng một món (lỗi 500) | BE | 1 | E-03 | `update` (branch_item_prices.rs) đổi từ `SELECT COUNT` + rẽ nhánh INSERT/UPDATE sang `INSERT ... ON DUPLICATE KEY UPDATE`; test 2 request đồng thời cùng branch_id+item_id không lỗi 500 (phát hiện ở audit 2026-12-07) |
| ✅ E-14 | Tránh ghi audit trùng khi "trở về giá chung" chạy đồng thời | BE | 1 | E-03 | `destroy` (branch_item_prices.rs) thêm `WHERE price IS NOT NULL` vào UPDATE, chỉ ghi `audit_logs`/`record_price_change` khi rows_affected ≥ 1; test 2 request đồng thời chỉ sinh 1 dòng audit (phát hiện ở audit 2026-12-07) |

### Làn F — Khách xem menu & giỏ · Bảng: `table_sessions` (tạo phiên)

F-04…F-12 làm được bằng dữ liệu giả ngay khi hợp đồng của E-11 đã chốt.

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ F-01 | Migration `table_sessions` | BE | 1 | D-03 | status open / closed / void; token phiên ngẫu nhiên |
| ✅ F-02 | API quét QR → kiểm tra → mở hoặc tham gia phiên | BE | 3 | F-01, B-05 | Sai token / bàn tắt / chi nhánh tạm đóng → mã lỗi riêng; BR-15 |
| ✅ F-03 | Khởi tạo phiên ở FE + trang lỗi QR thân thiện | FE | 2 | F-02 (hđ), N-16 | |
| ✅ F-04 | Type + dữ liệu giả menu khách | FE | 1 | E-11 (hđ) | |
| ✅ F-05 | Đầu trang menu: logo, chi nhánh, bàn, giờ mở cửa, thông báo | FE | 2 | F-04 | |
| ✅ F-06 | Thanh danh mục dính, cuộn tới danh mục | FE | 2 | F-04 | |
| ✅ F-07 | Thẻ món + danh sách món (nhãn, Tạm hết, ảnh lazy-load) | FE | 3 | F-04 | |
| ✅ F-08 | Tìm món bỏ dấu ("bun bo" → "Bún bò") | FE | 2 | F-07 | Test unit hàm bỏ dấu |
| ✅ F-09 | Bảng chi tiết món: chọn biến thể/topping theo min/max, ghi chú ≤ 200, số lượng | FE | 3 | F-07 | |
| ✅ F-10 | Hàm tính giá dòng và khóa gộp dòng | FE | 1 | F-04 | (biến thể + topping) × SL; test unit |
| ✅ F-11 | Store giỏ: thêm, gộp dòng, sửa, xóa, lưu theo phiên | FE | 3 | F-10 | Tải lại không mất (BR-12); test unit |
| ✅ F-12 | Màn giỏ hàng | FE | 3 | F-11 | |
| ✅ F-13 | Ngoài giờ mở cửa / ngoài khung giờ món | FE | 3 | F-07, B-05 | Khóa gọi, hiện "Bán từ 6:00" / giờ mở tiếp theo (BR-07, BR-08) |

## 6. Đợt 3 — Đơn, phục vụ, bếp (MVP)

### Làn H — Gửi đơn & đơn của bàn · Bảng: `order_batches`, `order_items`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ H-01 | Migration `order_batches`, `order_items` (gồm mốc thời gian từng trạng thái món) | BE | 2 | F-01 | Snapshot tên/giá/tùy chọn |
| ✅ H-02 | Hàm kiểm tra và định giá giỏ ở server | BE | 3 | E-10, H-01 | Trả lỗi theo dòng: hết món, đổi giá, ngoài khung giờ, tùy chọn sai (BR-01, BR-02, BR-08) |
| ✅ H-03 | Endpoint gửi lượt gọi | BE | 3 | H-02, F-02 | Idempotency (BR-03); 50 dòng × 99 phần (BR-17); tự xác nhận nếu `auto_confirm`; rate limit |
| ✅ H-04 | Màn xác nhận gửi đơn | FE | 2 | F-12, H-03 (hđ) | Chống bấm 2 lần; giỏ xóa khi thành công |
| ✅ H-05 | Xử lý lỗi hết món / đổi giá khi gửi | FE | 3 | H-04 | Bỏ món hết, đồng ý giá mới rồi gửi lại |
| ✅ H-06 | API đơn của bàn (mọi lượt gọi trong phiên) | BE | 2 | H-01 | |
| ✅ H-07 | Trang "Đơn của bàn" | FE | 3 | H-06 (hđ) | Trạng thái từng món; tổng tham khảo không tính món hủy |
| ✅ H-08 | Khách tự hủy món Chờ xác nhận: API + nút | BE+FE | 2 | H-07 | Từ Đang làm trở đi bị chặn |
| ✅ H-09 | Trang "Cảm ơn quý khách" khi phiên đã đóng | FE | 1 | H-07, S-09 | BR-06 |

### Làn S — Nhân viên phục vụ · Bảng: `table_sessions` (đóng/chuyển/gộp)

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ S-01 | API lượt gọi chờ xác nhận + xác nhận | BE | 3 | H-03, A-05 | Món sang Đang làm, ghi `confirmed_by` |
| ✅ S-02 | Màn lượt gọi chờ xác nhận | FE | 3 | S-01 (hđ), N-17 | |
| ✅ S-03 | API sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú) | BE | 2 | S-01 | |
| ✅ S-04 | UI sửa lượt gọi | FE | 2 | S-02, S-03 (hđ) | |
| ✅ S-05 | API hủy món | BE | 2 | S-01, N-10 | NV hủy món chờ; món đang làm chỉ Manager/Owner, bắt buộc lý do (BR-09); ghi nhật ký |
| ✅ S-06 | UI hủy món + chọn lý do | FE | 2 | S-02, S-05 (hđ) | |
| ✅ S-07 | API đóng bàn | BE | 2 | S-01 | Cảnh báo khi còn món Chờ xác nhận/Đang làm; ghi nhật ký |
| ✅ S-08 | API mở lại phiên trong 10 phút | BE | 2 | S-07 | Chỉ Manager/Owner; ghi nhật ký |
| ✅ S-09 | UI đóng bàn / mở lại | FE | 2 | S-07 (hđ), S-08 (hđ) | |
| ✅ S-10 | API "Chờ bưng" + đánh dấu Đã phục vụ | BE | 2 | K-03 | |
| ✅ S-11 | Màn "Chờ bưng" | FE | 2 | S-10 (hđ) | |
| ✅ S-12 | API sơ đồ bàn (trạng thái, thời gian ngồi, tổng món) | BE | 2 | S-01, D-03 | |
| ✅ S-13 | Màn sơ đồ bàn theo khu vực | FE | 3 | S-12 (hđ) | Màu: Trống / Có khách / Chờ xác nhận / Gọi nhân viên |
| ✅ S-14 | Mở bàn thủ công: API + nút | BE+FE | 2 | S-13 | |
| ✅ S-15 | Thêm món hộ khách (dùng lại menu + giỏ của F) | BE+FE | 3 | S-14, F-12 | `source = staff` |
| ✅ S-16 | API chuyển bàn | BE | 2 | S-12 | Chỉ sang bàn trống cùng chi nhánh |
| ✅ S-17 | UI chuyển bàn | FE | 2 | S-13, S-16 (hđ) | |
| ✅ S-18 | API gộp bàn | BE | 3 | S-12 | QR các bàn vào cùng phiên; không gộp khác chi nhánh |
| ✅ S-19 | UI gộp bàn | FE | 2 | S-13, S-18 (hđ) | |
| ✅ S-20 | Job phiên mở quá lâu | BE | 2 | S-07 | 6 giờ không lượt gọi và chưa có món → tự đóng; có món → chỉ cảnh báo (BR-11) |

### Làn K — Màn hình bếp (KDS)

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ K-01 | API món cần làm theo trạm | BE | 2 | S-01, A-08 | Chỉ món của trạm, chi nhánh mình; cũ nhất lên đầu |
| ✅ K-02 | Màn KDS: thẻ theo lượt gọi | FE | 3 | K-01 (hđ), N-18 | Bàn, giờ gọi, thời gian chờ, ghi chú tô nổi |
| ✅ K-03 | API chuyển món / cả thẻ Đang làm → Sẵn sàng, hoàn tác | BE | 2 | K-01 | |
| ✅ K-04 | Bấm chuyển trạng thái + nút Hoàn tác 10 giây | FE | 3 | K-02, K-03 (hđ) | |
| ✅ K-05 | Thẻ quá ngưỡng đổi màu | FE | 1 | K-02, B-07 | |
| ✅ K-06 | Chế độ gộp món ("Phở bò × 7") | FE | 2 | K-02 | Test unit hàm gộp |

### Làn G — Gọi nhân viên · Bảng: `service_requests`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ G-01 | Migration + API khách gọi nhân viên | BE | 3 | F-02 | Mỗi loại 1 yêu cầu mở/bàn; chống spam 30 giây; rate limit |
| ✅ G-02 | Nút gọi nhân viên trên trang khách | FE | 2 | G-01 (hđ), F-05 | |
| ✅ G-03 | API + UI nhân viên xử lý yêu cầu | BE+FE | 3 | G-01, S-13 | Ghi `handled_by`; bàn nhấp nháy trên sơ đồ |

### Làn RT — Thời gian thực

Có thể bắt đầu sau N-05; mỗi hạng mục chỉ thêm một nhóm sự kiện vào tính năng đã có.

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ RT-01 | Ủy quyền kênh `branch.{id}.service`, `branch.{id}.kitchen` | BE | 2 | N-05, A-05 | Test từ chối chi nhánh khác, sai vai trò |
| ✅ RT-02 | Ủy quyền kênh `user.{id}` | BE | 1 | RT-01 | |
| ✅ RT-03 | Composable Echo dùng chung + trạng thái kết nối | FE | 3 | N-05 | Hiện "Mất kết nối", tự nối lại (BR-12) |
| ✅ RT-04 | Sự kiện lượt gọi mới → màn nhân viên | BE+FE | 2 | RT-01, RT-03, S-02 | Trễ < 2 giây |
| ✅ RT-05 | Sự kiện đã xác nhận / hủy món → KDS | BE+FE | 2 | RT-01, RT-03, K-02 | |
| ✅ RT-06 | Kênh `session.{token}`: trạng thái món | BE+FE | 2 | RT-03, H-07 | |
| ✅ RT-07 | Kênh `session.{token}`: đóng bàn, chuyển bàn | BE+FE | 2 | RT-06, S-09, S-17 | |
| ✅ RT-08 | Kênh `branch.{id}.menu`: hết món, đổi giá | BE+FE | 3 | RT-03, E-11, F-07 | Menu khách cập nhật ngay (BR-01) |
| ✅ RT-09 | Âm thanh khi có lượt gọi mới / thẻ KDS mới | FE | 2 | RT-04, RT-05 | Nút bật âm thanh (trình duyệt chặn tự phát) |
| ✅ RT-10 | Nhắc lượt gọi chờ quá 3 phút | FE | 2 | RT-09 | Tô đỏ, nhắc lại âm thanh |
| ✅ RT-11 | Sự kiện gọi nhân viên + món sẵn sàng | BE+FE | 2 | RT-04, G-03, S-11 | |
| ✅ RT-12 | Đồng bộ lại dữ liệu sau khi nối lại | FE | 3 | RT-03 | Tải lại danh sách của màn đang mở |

## 7. Đợt 4 — Báo cáo, giá, món riêng

### Làn R — Báo cáo · chỉ đọc

"Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng. Làm trước được bằng seeder đơn mẫu R-00.

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ R-00 | Seeder đơn mẫu nhiều ngày, nhiều chi nhánh | BE | 3 | H-01 | |
| ✅ R-01 | API doanh thu theo ngày của chi nhánh | BE | 3 | R-00 | Manager chỉ thấy chi nhánh mình (**MVP**) |
| ✅ R-02 | Màn doanh thu theo ngày | FE | 3 | R-01 (hđ) | **MVP** |
| ✅ R-03 | Theo tuần/tháng, số phiên, số món, trung bình/bàn | BE+FE | 2 | R-02 | **MVP** |
| ✅ R-04 | API top món bán chạy / bán ế (danh mục, khung giờ) | BE | 2 | R-00 | |
| ✅ R-05 | Màn top món | FE | 2 | R-04 (hđ) | |
| ✅ R-06 | Báo cáo hủy món: API + màn | BE+FE | 3 | R-00, S-05 | Ai, chi nhánh, lúc nào, lý do, giá trị |
| ✅ R-07 | Thời gian phục vụ trung bình: API + màn | BE+FE | 3 | R-00, S-10 | Gọi → xác nhận → sẵn sàng → phục vụ |
| ✅ R-08 | Xuất CSV | BE | 3 | R-01, N-02 | Bucket riêng tư, tải bằng URL tạm |
| ✅ R-09 | Tổng hợp toàn chuỗi (Owner) | BE+FE | 2 | R-02 | |
| ✅ R-10 | So sánh chi nhánh cạnh nhau (Owner) | BE+FE | 3 | R-09 | |

### Làn Q — Lịch sử giá & sửa giá hàng loạt · Bảng: `price_history`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ Q-01 | Migration `price_history` + ghi khi đổi giá chung và giá chi nhánh | BE | 2 | C-04, E-03 | |
| ✅ Q-02 | Xem lịch sử giá của món | FE | 2 | Q-01 (hđ) | Thời điểm, người sửa, cũ → mới; đã chạy được thật từ khi có `Q-07` |
| ✅ Q-03 | API đổi giá chung kèm danh sách chi nhánh đang giữ giá riêng | BE | 2 | Q-01 | BR-13: tùy chọn áp đè lên giá riêng |
| ✅ Q-04 | Màn xác nhận đổi giá chung (BR-13) | FE | 2 | Q-03 (hđ) | |
| ✅ Q-05 | API sửa giá hàng loạt (%, số tiền, phạm vi) + xem trước | BE | 3 | Q-01 | Làm tròn theo cấu hình |
| ✅ Q-06 | Màn sửa giá hàng loạt + xem trước | FE | 3 | Q-05 (hđ) | |
| ✅ Q-07 | API đọc lịch sử giá của món (`GET /menu-items/{id}/price-history`) | BE | 1 | Q-01 | Khớp hợp đồng FE đã có ở Q-02 (`items: [{id, branch_id, branch_name, old_price, new_price, changed_by, changed_at}]`), mới nhất trước |

### Làn P — Món riêng chi nhánh & duyệt · Bảng: `item_approvals`, cột `approval_status`

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ P-01 | Migration `item_approvals`, cột `approval_status` | BE | 2 | C-03 | |
| ✅ P-02 | API Manager tạo/sửa món riêng ở trạng thái Nháp, gửi duyệt | BE | 3 | P-01, A-05 | Món riêng không hiện ở chi nhánh khác |
| ✅ P-03 | Màn món riêng của chi nhánh (Manager) | FE | 3 | P-02 (hđ), C-07 | Hiện trạng thái và lý do từ chối |
| ✅ P-04 | API Owner duyệt / từ chối (bắt buộc lý do) | BE | 2 | P-02, N-10 | Ghi nhật ký |
| ✅ P-05 | Màn hàng chờ duyệt (Owner) | FE | 3 | P-04 (hđ) | |
| ✅ P-06 | Menu khách chỉ lấy món riêng Đã duyệt | BE | 2 | P-04, E-10 | |
| ✅ P-07 | Sửa món đã duyệt → lưu bản đề xuất, khách vẫn thấy bản cũ | BE | 3 | P-06 | Tên/giá/ảnh/mô tả phải duyệt lại; báo hết món thì không |
| ✅ P-08 | Thông báo món chờ duyệt / kết quả duyệt | BE+FE | 2 | P-04, RT-02 | Qua kênh `user.{id}` |

### Làn T — Kiểm thử bổ sung · không tạo bảng mới

Vá lỗ hổng kiểm thử đã ghi nhận ở `yeu-cau-phi-chuc-nang.md`/audit nhưng chưa có test, và phủ các luồng xuyên nhiều làn mà test theo từng hạng mục không chạm tới (mỗi test theo lane chỉ kiểm riêng endpoint/màn của lane đó).

| Mã | Hạng mục | Phạm vi | Giờ | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- | --- |
| ✅ T-01 | Test phiên đăng nhập hết hạn/bị khóa giữa chừng bị từ chối | BE | 2 | A-02 | Request với session đã hết hạn hoặc tài khoản vừa bị khóa (A-09) trả 401, không dùng được API cũ bằng session đó |
| ✅ T-02 | Test chặn hồi quy N+1 ở báo cáo tổng hợp toàn chuỗi | BE | 2 | R-09 | Đếm số câu lệnh SQL khi tăng số chi nhánh không tăng tuyến tính; test đỏ nếu sau này ai thêm lại vòng lặp gọi `revenue_data()` theo từng chi nhánh |
| T-03 | Test luồng đầy đủ: quét QR → gọi món → bếp xác nhận → phục vụ → đóng bàn | E2E (agent-browser) | 3 | H-03, K-03, S-10, S-07 | Chạy thật qua trình duyệt (không mock), đối chiếu trạng thái cuối của bàn/đơn/món khớp từng bước, kèm ảnh chụp mỗi bước làm bằng chứng |
| ✅ T-04 | Test 2 nhân viên cùng thao tác một món (concurrency) | BE | 3 | S-05 | Hai yêu cầu đồng thời hủy cùng `order_item` đang Chờ xác nhận → chỉ một thành công, cái sau nhận lỗi rõ ràng, không lưu dữ liệu mâu thuẫn |

#### Chi tiết test case

- **T-01** (`cargo test`, không cần agent-browser — chỉ gọi API trực tiếp):
  1. Đăng nhập lấy session hợp lệ, gọi một API bất kỳ → 200.
  2. Xóa/làm hết hạn session đó thẳng trong DB (giả lập hết hạn, không cần chờ thật), gọi lại cùng API bằng cookie cũ → 401 `unauthenticated`.
  3. Đăng nhập lại, Owner/Manager khóa tài khoản đó (A-09) ở giữa phiên đang mở, request kế tiếp bằng session cũ → 401 (đã xử lý ở A-09, ở đây chỉ thêm test hồi quy).
- **T-02** (`cargo test`, không cần agent-browser — đếm query thật qua log/hook của DB test):
  1. Seed 1 chi nhánh, gọi báo cáo tổng hợp toàn chuỗi (R-09), đếm số câu lệnh SQL thực thi.
  2. Seed thêm N chi nhánh (vd. 5, 10), gọi lại, đếm số câu lệnh SQL.
  3. Assert số câu lệnh không tăng theo N (hằng số hoặc tăng rất chậm, không tuyến tính) — đỏ nếu code quay lại gọi `revenue_data()` trong vòng lặp theo chi nhánh.
- **T-03** (**bắt buộc dùng `agent-browser`**, chạy trên app thật đã khởi động — đọc `CLAUDE.md` gốc, `agent-browser skills get core` nếu chưa dùng lần nào trong phiên):
  1. Mở tab khách: quét QR (vào thẳng URL bàn), chọn món, gửi đơn — chụp ảnh sau khi gửi thành công.
  2. Mở tab nhân viên phục vụ (đăng nhập `staff`): thấy lượt gọi Chờ xác nhận, xác nhận — chụp ảnh.
  3. Mở tab bếp (đăng nhập `kitchen`): thấy món ở trạm đúng, chuyển Đang làm → Sẵn sàng — chụp ảnh.
  4. Quay lại tab phục vụ: thấy món ở "Chờ bưng", đánh dấu Đã phục vụ — chụp ảnh.
  5. Đóng bàn (phục vụ hoặc quản lý) — chụp ảnh màn sơ đồ bàn về Trống.
  6. Đối chiếu dữ liệu cuối qua API (`order_batches`/`order_items`/`table_sessions`) khớp đúng trạng thái đã thấy trên UI ở từng bước.
  Lưu ảnh từng bước vào `.specify/specs/T-03/evidence/` làm bằng chứng — đây là tiêu chí xong thay cho `cargo test`/`npm run test:unit` thuần (T-03 không viết test tự động tái chạy được bằng agent-browser, chỉ ghi lại bằng chứng đã chạy qua UI thật một lần; nếu muốn tái chạy tự động, cân nhắc Playwright ở phạm vi riêng, ngoài T-03).
- **T-04** (`cargo test`, không dùng agent-browser — race condition cần độ chính xác thời gian mà trình duyệt không đảm bảo): gửi 2 request hủy cùng `order_item_id` gần như đồng thời (spawn 2 task async), assert đúng 1 cái trả 200, cái còn lại trả lỗi rõ ràng (409/404 tùy trạng thái), không có dòng dữ liệu nào ở trạng thái mâu thuẫn sau cùng.

## 8. Giai đoạn 2 và 3 (chưa chia nhỏ)

Sẽ chia thành hạng mục dưới 4 giờ khi MVP chạy ổn tại chi nhánh đầu tiên.

| Giai đoạn | Tính năng | Ghi chú phụ thuộc |
| --- | --- | --- |
| 2 | Sao chép chi nhánh (ghi đè menu, khu vực, cấu hình) | Làn B, D, E |
| 2 | In phiếu bếp máy in nhiệt | Làn K |
| 2 | Menu 2 ngôn ngữ (Việt/Anh) | Làn C, F — cần thêm cột tên/mô tả tiếng Anh |
| 2 | Báo cáo so sánh chi nhánh đầy đủ | R-10 |
| 3 | Combo & khuyến mãi theo giờ/chi nhánh | Làn C, E, H |
| 3 | Tích điểm khách hàng | Cần định danh khách — ngoài mô hình hiện tại |
| 3 | Mang đi, đặt trước | Cần luồng đơn không gắn bàn |

## 9. Gợi ý phân công khi có 3–4 người

Mỗi người giữ một số làn để ít chuyển ngữ cảnh; hết việc trong làn mình thì nhận hạng mục trên đường găng.

| Người | Làn chính | Ghi chú |
| --- | --- | --- |
| 1 (BE) | N-06…N-11, A (BE), C (BE), E (BE), H (BE) | Giữ đường găng phía backend |
| 2 (BE + hạ tầng) | N-01…N-05, N-19, N-21, N-22, B (BE), D (BE), S (BE), K (BE), G (BE), R (BE) | |
| 3 (FE khách) | N-13…N-16, N-23, F, H (FE), G-02, RT-03, RT-06…RT-08, RT-12 | Làm F bằng dữ liệu giả từ sớm |
| 4 (FE quản trị/vận hành) | N-17, N-18, N-20, A/B/C/D/E (FE), S (FE), K (FE), RT-09…RT-11 | |

Làn Q, P và phần còn lại của R chia cho ai rảnh trước sau M2.

## 10. Checklist tiến độ thi công

Bản phản chiếu dễ tick của các dấu `✅`/`🚧` trong bảng ở mục 3–7. Tick `- [x]` khi hạng mục đã `✅` trong bảng tương ứng; không tick trước đó, vì các bảng ở mục 3–7 vẫn là nguồn thẩm quyền (phụ thuộc, tiêu chí xong). `/sora-new-feature` tự đồng bộ ô này ở bước 6 khi đánh `✅` trong bảng.

### Đợt 0 — Nền tảng

- [x] `N-01` — Spike xác thực cho frontend tách riêng (cookie session hay token)
- [x] `N-02` — Spike Garage: URL tải lên tạm, URL công khai, URL tạm 5 phút
- [x] `N-03` — Spike Reverb tự host + queue worker, chốt driver queue
- [x] `N-04` — Spike Echo trên Vue nhận sự kiện
- [x] `N-05` — Spike `POST /broadcasting/auth` với cách xác thực đã chốt
- [x] `N-06` — MySQL cho test, bật `.refresh_database()`
- [x] `N-07` — Tách `routes/api` thành module theo làn
- [x] `N-08` — Migration `brand_settings`, `branches`
- [x] `N-09` — Migration `users`, `user_branches`
- [x] `N-10` — Migration `audit_logs` + hàm dùng chung ghi nhật ký
- [x] `N-11` — Seeder mẫu: 1 thương hiệu, 2 chi nhánh, 1 người mỗi vai trò
- [x] `N-12` — Quy ước lỗi JSON ở BE (mã lỗi, thông báo tiếng Việt, lỗi theo trường)
- [x] `N-13` — `api.ts` đọc lỗi theo quy ước + hiện lỗi theo trường trên form
- [x] `N-14` — Định dạng tiền VNĐ, giờ, ngày dùng chung (FE)
- [x] `N-15` — Router tách file theo bề mặt + chế độ sáng/tối
- [x] `N-16` — Layout khách (theo prototype)
- [x] `N-17` — Layout quản trị: thanh bên/thanh trên, thu gọn trên điện thoại
- [x] `N-18` — Layout KDS toàn màn hình
- [x] `N-19` — CI backend: fmt, clippy, test với MySQL
- [x] `N-20` — CI frontend: build, lint, test
- [x] `N-21` — API cấp URL tải ảnh lên + xác nhận ảnh (loại, ≤ 5 MB)
- [x] `N-22` — Nén ảnh về WebP ≤ 300 KB, cắt vuông
- [x] `N-23` — Component tải ảnh dùng chung (chọn, xem trước, tiến độ)

### Làn A — Tài khoản & phân quyền

- [x] `A-01` — API đăng nhập / đăng xuất / thông tin người đang đăng nhập
- [x] `A-02` — Giới hạn số lần đăng nhập sai
- [x] `A-03` — Màn đăng nhập + store phiên đăng nhập + chặn route cần đăng nhập
- [x] `A-04` — Middleware kiểm vai trò
- [x] `A-05` — Helper kiểm chi nhánh được giao
- [x] `A-06` — Chọn chi nhánh làm việc khi được giao nhiều
- [x] `A-07` — API danh sách / tạo / sửa nhân viên
- [x] `A-08` — Quy tắc Manager chỉ tạo staff/kitchen chi nhánh mình; gán trạm cho bếp
- [x] `A-09` — API khóa/mở tài khoản, đặt lại mật khẩu
- [x] `A-10` — Màn danh sách nhân viên (lọc vai trò, chi nhánh)
- [x] `A-11` — Form tạo/sửa nhân viên, khóa, đặt lại mật khẩu
- [x] `A-12` — Thu hồi phiên đăng nhập đang mở khi khóa tài khoản hoặc đặt lại mật khẩu
- [x] `A-13` — Chốt ngưỡng khóa đăng nhập sai và đưa bộ đếm sang kho dùng chung
- [x] `A-14` — Chụp bằng chứng giao diện trên backend thật: màn chọn chi nhánh và bộ chọn chi nhánh (A-06)
- [ ] `A-15` — (nice-to-have) Giảm khoảng hở đọc-rồi-ghi ở giới hạn đăng nhập sai

### Làn B — Thương hiệu & chi nhánh

- [x] `B-01` — API đọc/sửa thông tin thương hiệu
- [x] `B-02` — Màn thông tin thương hiệu (tên, màu, logo, ảnh bìa)
- [x] `B-03` — API danh sách / tạo / sửa chi nhánh
- [x] `B-04` — Màn danh sách + form chi nhánh
- [x] `B-05` — Hàm `is_open(branch, at)` + "giờ mở cửa tiếp theo"
- [x] `B-06` — Giờ mở cửa theo thứ + ngày nghỉ: API và form
- [x] `B-07` — Cấu hình chi nhánh: cho khách tự gọi, tự xác nhận, ngưỡng cảnh báo bếp
- [x] `B-08` — API tạm đóng / mở lại chi nhánh
- [x] `B-09` — Nút tạm đóng + trang QR "tạm nghỉ" cho khách
- [x] `B-10` — Chụp bằng chứng giao diện trên backend thật cho màn thương hiệu (B-02)
- [x] `B-11` — Sửa lỗi tải logo/ảnh bìa không lên khi chạy docker (URL ký dùng host nội bộ `garage`)

### Làn C — Menu chung

- [x] `C-01` — Migration `categories` + API thêm/sửa/ẩn/xóa, khung giờ
- [x] `C-02` — Màn danh mục
- [x] `C-03` — Migration `menu_items` + model
- [x] `C-04` — API tạo/sửa món + validate
- [x] `C-05` — API danh sách món (lọc), xóa mềm, đổi trạng thái
- [x] `C-06` — Màn danh sách món (lọc danh mục, trạng thái, tìm)
- [x] `C-07` — Form món: tên, danh mục, giá, giá gốc, mô tả, nhãn, trạm, trạng thái, khung giờ
- [x] `C-08` — Gắn ảnh vào món (form + lưu)
- [x] `C-09` — Migration `option_groups`, `options` + API
- [x] `C-10` — Màn nhóm tùy chọn và lựa chọn
- [x] `C-11` — Migration `item_option_groups` + API gắn/bỏ/sắp nhóm vào món
- [x] `C-12` — Phần gắn nhóm tùy chọn trong form món
- [x] `C-13` — API sắp thứ tự danh mục và món
- [x] `C-14` — Kéo thả sắp thứ tự (dùng được bằng cảm ứng)
- [x] `C-15` — Nhân bản món (cả nhóm tùy chọn)
- [x] `C-16` — Áp dụng món mới cho tất cả hoặc một số chi nhánh

### Làn D — Khu vực, bàn & QR

- [x] `D-01` — Migration `areas` + API
- [x] `D-02` — Màn khu vực
- [x] `D-03` — Migration `tables` + API CRUD + sinh token
- [x] `D-04` — API tạo bàn hàng loạt (B01–B20)
- [x] `D-05` — Màn bàn + hộp thoại tạo hàng loạt
- [x] `D-06` — API đổi QR (thu hồi token)
- [x] `D-07` — Tải QR PNG/SVG từng bàn + nút đổi QR
- [x] `D-08` — PDF in hàng loạt mẫu standee A6
- [x] `D-09` — QR chung chi nhánh (chỉ xem menu)

### Làn E — Ghi đè theo chi nhánh

- [x] `E-01` — Migration `branch_item_overrides` + API bật/tắt bán món tại chi nhánh
- [x] `E-02` — Màn "Menu tại chi nhánh" với công tắc bật/tắt
- [x] `E-03` — API giá riêng + "Trở về giá chung"
- [x] `E-04` — UI giá riêng + đánh dấu chi nhánh đang dùng giá riêng
- [x] `E-05` — API trạng thái Tạm hết theo chi nhánh
- [x] `E-06` — Màn báo hết món nhanh (công tắc Đang bán / Tạm hết)
- [x] `E-07` — Migration `branch_option_overrides` + API hết tùy chọn
- [x] `E-08` — Hết tùy chọn trong màn báo hết món
- [x] `E-09` — Khung giờ bán riêng chi nhánh: API + UI
- [x] `E-10` — Truy vấn menu hiệu lực của chi nhánh
- [x] `E-11` — Endpoint menu khách + cache theo chi nhánh + xóa cache khi đổi
- [x] `E-12` — "Tự mở bán lại đầu ngày mai": cờ + job
- [x] `E-13` — Sửa race condition khi 2 người cùng sửa giá riêng một món (lỗi 500)
- [x] `E-14` — Tránh ghi audit trùng khi "trở về giá chung" chạy đồng thời

### Làn F — Khách xem menu & giỏ

- [x] `F-01` — Migration `table_sessions`
- [x] `F-02` — API quét QR → kiểm tra → mở hoặc tham gia phiên
- [x] `F-03` — Khởi tạo phiên ở FE + trang lỗi QR thân thiện
- [x] `F-04` — Type + dữ liệu giả menu khách
- [x] `F-05` — Đầu trang menu: logo, chi nhánh, bàn, giờ mở cửa, thông báo
- [x] `F-06` — Thanh danh mục dính, cuộn tới danh mục
- [x] `F-07` — Thẻ món + danh sách món (nhãn, Tạm hết, ảnh lazy-load)
- [x] `F-08` — Tìm món bỏ dấu ("bun bo" → "Bún bò")
- [x] `F-09` — Bảng chi tiết món: chọn biến thể/topping theo min/max, ghi chú ≤ 200, số lượng
- [x] `F-10` — Hàm tính giá dòng và khóa gộp dòng
- [x] `F-11` — Store giỏ: thêm, gộp dòng, sửa, xóa, lưu theo phiên
- [x] `F-12` — Màn giỏ hàng
- [x] `F-13` — Ngoài giờ mở cửa / ngoài khung giờ món

### Làn H — Gửi đơn & đơn của bàn

- [x] `H-01` — Migration `order_batches`, `order_items` (gồm mốc thời gian từng trạng thái món)
- [x] `H-02` — Hàm kiểm tra và định giá giỏ ở server
- [x] `H-03` — Endpoint gửi lượt gọi
- [x] `H-04` — Màn xác nhận gửi đơn
- [x] `H-05` — Xử lý lỗi hết món / đổi giá khi gửi
- [x] `H-06` — API đơn của bàn (mọi lượt gọi trong phiên)
- [x] `H-07` — Trang "Đơn của bàn"
- [x] `H-08` — Khách tự hủy món Chờ xác nhận: API + nút
- [x] `H-09` — Trang "Cảm ơn quý khách" khi phiên đã đóng

### Làn S — Nhân viên phục vụ

- [x] `S-01` — API lượt gọi chờ xác nhận + xác nhận
- [x] `S-02` — Màn lượt gọi chờ xác nhận
- [x] `S-03` — API sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú)
- [x] `S-04` — UI sửa lượt gọi
- [x] `S-05` — API hủy món
- [x] `S-06` — UI hủy món + chọn lý do
- [x] `S-07` — API đóng bàn
- [x] `S-08` — API mở lại phiên trong 10 phút
- [x] `S-09` — UI đóng bàn / mở lại
- [x] `S-10` — API "Chờ bưng" + đánh dấu Đã phục vụ
- [x] `S-11` — Màn "Chờ bưng"
- [x] `S-12` — API sơ đồ bàn (trạng thái, thời gian ngồi, tổng món)
- [x] `S-13` — Màn sơ đồ bàn theo khu vực
- [x] `S-14` — Mở bàn thủ công: API + nút
- [x] `S-15` — Thêm món hộ khách (dùng lại menu + giỏ của F)
- [x] `S-16` — API chuyển bàn
- [x] `S-17` — UI chuyển bàn
- [x] `S-18` — API gộp bàn
- [x] `S-19` — UI gộp bàn
- [x] `S-20` — Job phiên mở quá lâu

### Làn K — Màn hình bếp (KDS)

- [x] `K-01` — API món cần làm theo trạm
- [x] `K-02` — Màn KDS: thẻ theo lượt gọi
- [x] `K-03` — API chuyển món / cả thẻ Đang làm → Sẵn sàng, hoàn tác
- [x] `K-04` — Bấm chuyển trạng thái + nút Hoàn tác 10 giây
- [x] `K-05` — Thẻ quá ngưỡng đổi màu
- [x] `K-06` — Chế độ gộp món ("Phở bò × 7")

### Làn G — Gọi nhân viên

- [x] `G-01` — Migration + API khách gọi nhân viên
- [x] `G-02` — Nút gọi nhân viên trên trang khách
- [x] `G-03` — API + UI nhân viên xử lý yêu cầu

### Làn RT — Thời gian thực

- [x] `RT-01` — Ủy quyền kênh `branch.{id}.service`, `branch.{id}.kitchen`
- [x] `RT-02` — Ủy quyền kênh `user.{id}`
- [x] `RT-03` — Composable Echo dùng chung + trạng thái kết nối
- [x] `RT-04` — Sự kiện lượt gọi mới → màn nhân viên
- [x] `RT-05` — Sự kiện đã xác nhận / hủy món → KDS
- [x] `RT-06` — Kênh `session.{token}`: trạng thái món
- [x] `RT-07` — Kênh `session.{token}`: đóng bàn, chuyển bàn
- [x] `RT-08` — Kênh `branch.{id}.menu`: hết món, đổi giá
- [x] `RT-09` — Âm thanh khi có lượt gọi mới / thẻ KDS mới
- [x] `RT-10` — Nhắc lượt gọi chờ quá 3 phút
- [x] `RT-11` — Sự kiện gọi nhân viên + món sẵn sàng
- [x] `RT-12` — Đồng bộ lại dữ liệu sau khi nối lại

### Làn R — Báo cáo

- [x] `R-00` — Seeder đơn mẫu nhiều ngày, nhiều chi nhánh
- [x] `R-01` — API doanh thu theo ngày của chi nhánh
- [x] `R-02` — Màn doanh thu theo ngày
- [x] `R-03` — Theo tuần/tháng, số phiên, số món, trung bình/bàn
- [x] `R-04` — API top món bán chạy / bán ế (danh mục, khung giờ)
- [x] `R-05` — Màn top món
- [x] `R-06` — Báo cáo hủy món: API + màn
- [x] `R-07` — Thời gian phục vụ trung bình: API + màn
- [x] `R-08` — Xuất CSV
- [x] `R-09` — Tổng hợp toàn chuỗi (Owner)
- [x] `R-10` — So sánh chi nhánh cạnh nhau (Owner)

### Làn Q — Lịch sử giá & sửa giá hàng loạt

- [x] `Q-01` — Migration `price_history` + ghi khi đổi giá chung và giá chi nhánh
- [x] `Q-02` — Xem lịch sử giá của món
- [x] `Q-03` — API đổi giá chung kèm danh sách chi nhánh đang giữ giá riêng
- [x] `Q-04` — Màn xác nhận đổi giá chung (BR-13)
- [x] `Q-07` — API đọc lịch sử giá của món
- [x] `Q-05` — API sửa giá hàng loạt (%, số tiền, phạm vi) + xem trước
- [x] `Q-06` — Màn sửa giá hàng loạt + xem trước

### Làn P — Món riêng chi nhánh & duyệt

- [x] `P-01` — Migration `item_approvals`, cột `approval_status`
- [x] `P-02` — API Manager tạo/sửa món riêng ở trạng thái Nháp, gửi duyệt
- [x] `P-03` — Màn món riêng của chi nhánh (Manager)
- [x] `P-04` — API Owner duyệt / từ chối (bắt buộc lý do)
- [x] `P-05` — Màn hàng chờ duyệt (Owner)
- [x] `P-06` — Menu khách chỉ lấy món riêng Đã duyệt
- [x] `P-07` — Sửa món đã duyệt → lưu bản đề xuất, khách vẫn thấy bản cũ
- [x] `P-08` — Thông báo món chờ duyệt / kết quả duyệt

### Làn T — Kiểm thử bổ sung

- [x] `T-01` — Test phiên đăng nhập hết hạn/bị khóa giữa chừng bị từ chối
- [x] `T-02` — Test chặn hồi quy N+1 ở báo cáo tổng hợp toàn chuỗi
- [ ] `T-03` — Test luồng đầy đủ: quét QR → gọi món → bếp xác nhận → phục vụ → đóng bàn
- [x] `T-04` — Test 2 nhân viên cùng thao tác một món (concurrency)
