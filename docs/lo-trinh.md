# Lộ trình triển khai — Sora Restaurant

Cập nhật: 04/12/2026 · Đi kèm [nghiệp vụ](nghiep-vu.md) và [yêu cầu phi chức năng](yeu-cau-phi-chuc-nang.md)

Tài liệu này chia lộ trình ở mục 9 của file nghiệp vụ thành các **hạng mục nhỏ** để nhiều người (hoặc nhiều phiên Claude) làm song song mà ít giẫm chân nhau. Nghiệp vụ chi tiết vẫn lấy theo `nghiep-vu.md`; ở đây chỉ ghi phạm vi, phụ thuộc và tiêu chí xong.

## 1. Nguyên tắc chia việc

- **Đủ nhỏ**: mỗi hạng mục 1–3 ngày công cho một người, gộp được thành 1 PR, có thể demo hoặc test độc lập.
- **Cắt dọc khi được**: một hạng mục gồm migration + API + màn hình + test của cùng một tính năng. Nếu tách BE/FE thì ghi rõ hậu tố `-be` / `-fe` và FE làm trước bằng dữ liệu giả theo hợp đồng API.
- **Hợp đồng API đi trước**: mỗi làn chốt kiểu dữ liệu (TS type trong `app/fe/src/types/` + mô tả endpoint trong PR) trước khi code, để FE và BE chạy song song.
- **Mỗi làn sở hữu bảng riêng**: migration của bảng nào chỉ do làn sở hữu bảng đó viết (xem cột "Bảng" ở mỗi làn). Làn khác cần cột mới thì xin làn sở hữu.
- **Chỉ phụ thuộc vào thứ đã xong**: một hạng mục chỉ bắt đầu khi các mã trong cột "Phụ thuộc" đã merge (hoặc đã có hợp đồng API + dữ liệu giả, nếu ghi `(hđ)`).

### Điểm hay xung đột khi làm song song

| Chỗ | Cách tránh |
| --- | --- |
| `app/be/src/routes/api.rs` | Mỗi làn một hàm `routes` trong module riêng (`src/routes/api/menu.rs`, `.../orders.rs`…); `api.rs` chỉ gọi các hàm đó — làm sẵn ở N-04 |
| `database/migrations/` | Tên file có tiền tố thời gian; mỗi hạng mục chỉ thêm file mới, không sửa migration đã merge |
| `app/fe/src/router/index.ts` | Mỗi bề mặt (khách / quản trị / KDS) một file route con — làm sẵn ở N-06 |
| Seed dữ liệu mẫu | Mỗi làn một seeder riêng, seeder tổng chỉ gọi lần lượt |

### Định nghĩa "xong" (áp dụng mọi hạng mục)

- Đúng nghiệp vụ và quy tắc BR liên quan trong `nghiep-vu.md`; phân quyền kiểm tra ở server theo vai trò và chi nhánh.
- Có test: BE (`cargo test`) cho API và quy tắc; FE (`npm run test:unit`) cho logic tính toán/store.
- Qua `cargo fmt --check`, `cargo clippy --all-targets`, `npm run build`, `npm run lint`.
- Màn hình dùng được ở ~390 px, ~820 px, ≥ 1280 px.
- Thao tác cần nhật ký (sửa giá, hủy món, đóng bàn, duyệt món) đã ghi `audit_logs`.

## 2. Tổng quan theo đợt

Mỗi đợt có nhiều **làn** chạy song song; trong một làn, các hạng mục thường làm nối tiếp. Đợt sau chỉ cần những hạng mục được nêu trong cột "Phụ thuộc", không cần chờ cả đợt trước xong.

```mermaid
flowchart LR
    N[Đợt 0<br/>Nền tảng] --> A[Làn A<br/>Tài khoản]
    N --> B[Làn B<br/>Thương hiệu & chi nhánh]
    N --> C[Làn C<br/>Menu chung]
    B --> D[Làn D<br/>Bàn & QR]
    B --> E[Làn E<br/>Ghi đè chi nhánh]
    C --> E
    D --> F[Làn F<br/>Khách xem menu & giỏ]
    E --> F
    F --> H[Làn H<br/>Gửi đơn & đơn của bàn]
    H --> S[Làn S<br/>Nhân viên phục vụ]
    H --> K[Làn K<br/>Bếp - KDS]
    H --> G[Làn G<br/>Gọi nhân viên]
    N --> RT[Làn RT<br/>Thời gian thực]
    RT --> S
    RT --> K
    C --> P[Làn P<br/>Món riêng chi nhánh]
    E --> GIA[Làn Q<br/>Lịch sử & sửa giá hàng loạt]
    S --> R[Làn R<br/>Báo cáo]
```

| Mốc | Hạng mục cần xong | Demo được |
| --- | --- | --- |
| **M1 — Menu số** | Đợt 0, A-01, B-01…B-03, C-01…C-05, D-01…D-03, E-01…E-03, E-06, F-01…F-05 | Quét QR thật → xem menu đúng chi nhánh, đúng giá, cho món vào giỏ |
| **M2 — Gọi món trọn vòng** | H-01…H-03, S-01, S-04, K-01, K-02, RT-01…RT-04 | Khách gửi đơn → nhân viên xác nhận → bếp làm → phục vụ → đóng bàn, cập nhật tức thời |
| **M3 — Vận hành đủ (MVP)** | Các hạng mục còn lại có nhãn MVP | Chạy thử thật tại 1 chi nhánh |
| **M4 — Chuỗi** | Làn P, làn Q, R-05, R-06, giai đoạn 2 | Nhiều chi nhánh, Owner duyệt món, so sánh chi nhánh |

## 3. Đợt 0 — Nền tảng

Các hạng mục trong đợt này **độc lập với nhau**, làm song song được ngay. Spike là việc thử nghiệm có kết luận ghi vào `yeu-cau-phi-chuc-nang.md` mục 7.

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| N-01 | Spike xác thực cho frontend tách riêng | BE+FE | — | Chốt cookie session hay token; gọi được 1 API cần đăng nhập và `POST /broadcasting/auth` từ Vue |
| N-02 | Spike Garage (S3) | BE | — | Upload qua `temporary_upload_url`, đọc URL công khai, URL tạm 5 phút chạy được với Garage |
| N-03 | Spike Reverb tự host + Echo Vue; chốt driver queue | BE+FE | — | Phát 1 sự kiện từ API, trang Vue nhận được; ghi cách chạy Reverb + worker |
| N-04 | MySQL cho test, bật `.refresh_database()`, chia `routes/api` theo module | BE | — | `cargo test` chạy trên DB sạch; có khung module route theo làn |
| N-05 | Migration lõi: `brand_settings`, `branches`, `users`, `user_branches`, `audit_logs` + seeder mẫu | BE | — | Migrate được; seed 1 thương hiệu, 2 chi nhánh, 1 người mỗi vai trò; có hàm dùng chung ghi `audit_logs` |
| N-06 | Khung frontend 3 bề mặt | FE | — | Layout khách (`/m/...`), quản trị (`/admin`), KDS (`/kds`) theo prototype; router tách file; sáng/tối |
| N-07 | CI | BE+FE | — | Pipeline chạy fmt/clippy/test cho BE và build/lint/test cho FE trên mỗi PR |
| N-08 | Hợp đồng API chung | BE+FE | — | Quy ước lỗi JSON (mã lỗi, thông báo tiếng Việt, lỗi theo trường), phân trang, định dạng tiền/giờ; client `api.ts` đọc được lỗi đó |

## 4. Đợt 1 — Dữ liệu gốc (MVP)

Bốn làn A, B, C, D chạy song song sau khi có N-05 (và N-01 cho làn A).

### Làn A — Tài khoản & phân quyền · Bảng: `users`, `user_branches`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| A-01 | Đăng nhập / đăng xuất bằng SĐT hoặc email + mật khẩu | BE+FE | N-01, N-05 | Mật khẩu băm argon2/bcrypt; khóa tài khoản `active=false`; giới hạn số lần thử |
| A-02 | Middleware phân quyền theo vai trò + chi nhánh được giao | BE | A-01 | Helper dùng chung cho mọi làn; test: staff chi nhánh A không đọc được dữ liệu chi nhánh B |
| A-03 | Chọn chi nhánh làm việc khi được giao nhiều | FE | A-01 | Chọn sau đăng nhập, đổi được trên thanh trên; lưu cho phiên đăng nhập |
| A-04 | Quản lý nhân viên | BE+FE | A-02 | Owner quản lý mọi người; Manager chỉ tạo staff/kitchen cho chi nhánh mình; gán trạm cho bếp; đặt lại mật khẩu |

### Làn B — Thương hiệu & chi nhánh · Bảng: `brand_settings`, `branches`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| B-01 | Thông tin thương hiệu (tên, logo, ảnh bìa, màu) | BE+FE | N-02, A-02 | Chỉ Owner sửa; ảnh lên Garage |
| B-02 | Danh sách & tạo/sửa chi nhánh | BE+FE | A-02 | Mã chi nhánh duy nhất (dùng trong URL QR); địa chỉ, SĐT, thông báo đầu menu |
| B-03 | Giờ mở cửa theo thứ + ngày nghỉ | BE+FE | B-02 | Hàm dùng chung `is_open(branch, at)` và "giờ mở cửa tiếp theo" (BR-07), có test múi giờ VN |
| B-04 | Cấu hình chi nhánh: cho khách tự gọi, tự động xác nhận, ngưỡng cảnh báo bếp | BE+FE | B-02 | `auto_confirm` mặc định false |
| B-05 | Tạm đóng / mở lại chi nhánh | BE+FE | B-02, S-04 | Chặn tạm đóng khi còn phiên mở (BR-16); QR hiện thông báo tạm nghỉ |

### Làn C — Menu chung · Bảng: `categories`, `menu_items`, `option_groups`, `options`, `item_option_groups`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| C-01 | Danh mục: thêm/sửa/ẩn/xóa, khung giờ danh mục | BE+FE | A-02 | Không xóa danh mục còn món |
| C-02 | Món: tạo/sửa/xóa mềm, nhãn, trạm, trạng thái, khung giờ | BE+FE | C-01 | Validate theo bảng mục 4.2 (tên 1–80, giá nguyên ≥ 0 làm tròn, giá gốc > giá bán…) |
| C-03 | Ảnh món: tải thẳng lên Garage, nén WebP ≤ 300 KB, cắt vuông | BE+FE | N-02, C-02 | Từ chối file > 5 MB hoặc sai định dạng |
| C-04 | Nhóm tùy chọn & lựa chọn (dùng chung cho nhiều món) | BE+FE | A-02 | min/max chọn, giá cộng thêm, hết lựa chọn |
| C-05 | Gắn nhóm tùy chọn vào món | BE+FE | C-02, C-04 | Sắp thứ tự nhóm trong món |
| C-06 | Kéo thả sắp thứ tự danh mục và món | FE+BE | C-02 | Dùng tốt bằng cảm ứng |
| C-07 | Nhân bản món | BE+FE | C-05 | Sao chép cả tùy chọn, tên thêm hậu tố "(bản sao)" |
| C-08 | Áp dụng món mới cho tất cả hoặc một số chi nhánh | BE+FE | C-02, E-01 | Mặc định tất cả chi nhánh |

### Làn D — Khu vực, bàn & QR · Bảng: `areas`, `tables`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| D-01 | Khu vực theo chi nhánh | BE+FE | B-02 | Sắp thứ tự |
| D-02 | Bàn: tạo lẻ và hàng loạt (B01–B20), bật/tắt | BE+FE | D-01 | Tên không trùng trong chi nhánh |
| D-03 | Token QR + đổi QR (thu hồi) | BE | D-02 | Token ngẫu nhiên ≥ 12 ký tự, duy nhất; đổi xong token cũ hết hiệu lực ngay, ghi nhật ký |
| D-04 | Tải QR PNG/SVG từng bàn | FE | D-03 | URL dạng `/m/<mã-chi-nhánh>/<token-bàn>` |
| D-05 | PDF in hàng loạt mẫu standee A6 | BE hoặc FE | D-03, B-01 | Có logo, tên chi nhánh, tên bàn, dòng hướng dẫn |
| D-06 | QR chung chi nhánh (chỉ xem menu) | BE+FE | D-03, F-01 | Vào menu ở chế độ chỉ xem |

## 5. Đợt 2 — Menu theo chi nhánh & trang khách (MVP)

### Làn E — Ghi đè theo chi nhánh · Bảng: `branch_item_overrides`, `branch_option_overrides`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| E-01 | Bật/tắt bán món tại chi nhánh | BE+FE | C-02, B-02 | Owner mọi chi nhánh, Manager chi nhánh mình |
| E-02 | Giá riêng chi nhánh + "Trở về giá chung" | BE+FE | E-01 | Giá hiệu lực = `COALESCE(override.price, price)`; danh sách hiện rõ chi nhánh dùng giá riêng; ghi nhật ký |
| E-03 | Màn báo hết món nhanh (công tắc Đang bán / Tạm hết) | BE+FE | E-01 | Staff, kitchen dùng được; tùy chọn "tự mở bán lại đầu ngày mai" |
| E-04 | Hết tùy chọn theo chi nhánh | BE+FE | C-04, E-01 | Hiện trong màn báo hết món |
| E-05 | Khung giờ bán riêng chi nhánh | BE+FE | E-01 | Ghi đè khung giờ chung |
| E-06 | API menu hiệu lực cho khách + cache theo chi nhánh | BE | E-01…E-02, C-05 | Trả danh mục, món, tùy chọn, giá/tình trạng/khung giờ hiệu lực; xóa cache khi menu chung hoặc ghi đè đổi |
| E-07 | Job tự mở bán lại đầu ngày | BE | E-03 | Chạy theo giờ VN, có test |

### Làn F — Khách xem menu & giỏ · Bảng: `table_sessions` (tạo phiên)

F-02…F-05 làm được bằng dữ liệu giả ngay khi hợp đồng của E-06 đã chốt.

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| F-01 | Quét QR → kiểm tra → mở hoặc tham gia phiên bàn | BE+FE | D-03, B-03 | Sai token / bàn tắt / chi nhánh tạm đóng → trang lỗi thân thiện; QR chi nhánh A luôn về A (BR-15) |
| F-02 | Trang menu: đầu trang, thanh danh mục dính, danh sách món, nhãn, Tạm hết | FE | E-06 (hđ) | Ảnh lazy-load; món ẩn không hiện |
| F-03 | Tìm món bỏ dấu ("bun bo" → "Bún bò") | FE | F-02 | Có test unit cho hàm bỏ dấu |
| F-04 | Chi tiết món: biến thể, topping, ghi chú ≤ 200 ký tự, số lượng, giá dòng | FE | F-02 | Kiểm min/max chọn; giá dòng = (biến thể + topping) × SL; test unit |
| F-05 | Giỏ hàng lưu trên máy theo phiên | FE | F-04 | Gộp dòng trùng tùy chọn + ghi chú; sửa/xóa; tải lại không mất (BR-12) |
| F-06 | Ngoài giờ mở cửa / ngoài khung giờ món | FE+BE | F-02, B-03 | Khóa gọi món, hiện "Bán từ 6:00" / giờ mở cửa tiếp theo (BR-07, BR-08) |

## 6. Đợt 3 — Đơn, phục vụ, bếp (MVP)

### Làn H — Gửi đơn & đơn của bàn · Bảng: `order_batches`, `order_items`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| H-01 | API gửi lượt gọi | BE | E-06, F-01 | Tính lại giá ở server, snapshot tên/giá/tùy chọn; idempotency key (BR-03); giới hạn 50 dòng × 99 phần (BR-17); trả lỗi theo món khi hết/đổi giá (BR-01, BR-02); tự xác nhận nếu `auto_confirm` |
| H-02 | Màn xác nhận gửi đơn + xử lý lỗi hết món/đổi giá | FE | H-01 (hđ), F-05 | Khách bỏ món hết / đồng ý giá mới rồi gửi lại; giỏ xóa khi thành công |
| H-03 | Trang "Đơn của bàn" | BE+FE | H-01 | Mọi lượt gọi trong phiên, trạng thái từng món, tổng tham khảo (bỏ món hủy) |
| H-04 | Khách tự hủy món còn Chờ xác nhận | BE+FE | H-03 | Từ Đang làm trở đi không cho hủy |
| H-05 | Trang "Cảm ơn quý khách" khi phiên đã đóng | FE | H-03, S-04 | Không gọi được nữa (BR-06) |

### Làn S — Nhân viên phục vụ · Bảng: `table_sessions` (đóng/chuyển/gộp)

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| S-01 | Danh sách lượt gọi chờ xác nhận + xác nhận | BE+FE | H-01, A-02 | Xác nhận → món sang Đang làm; ghi `confirmed_by` |
| S-02 | Sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú) | BE+FE | S-01 | |
| S-03 | Hủy món (NV hủy món chờ; Manager/Owner hủy món đang làm, bắt buộc lý do) | BE+FE | S-01 | BR-09; ghi nhật ký |
| S-04 | Đóng bàn + mở lại trong 10 phút | BE+FE | S-01 | Cảnh báo khi còn món Chờ xác nhận/Đang làm; mở lại chỉ Manager/Owner, ghi nhật ký |
| S-05 | Danh sách "Chờ bưng" + đánh dấu Đã phục vụ | BE+FE | K-02 | |
| S-06 | Sơ đồ bàn trực tiếp | FE+BE | D-02, S-01 | Màu theo trạng thái, thời gian ngồi, tổng món đã gọi |
| S-07 | Mở bàn thủ công + thêm món hộ khách | BE+FE | S-01 | `source = staff` |
| S-08 | Chuyển bàn | BE+FE | S-06 | Chỉ sang bàn trống cùng chi nhánh; khách bàn cũ được chuyển theo |
| S-09 | Gộp bàn | BE+FE | S-06 | QR các bàn vào cùng phiên; không gộp khác chi nhánh |
| S-10 | Job phiên mở quá lâu | BE | S-04 | 6 giờ không có lượt gọi và chưa có món → tự đóng; có món → chỉ cảnh báo (BR-11) |

### Làn K — Màn hình bếp (KDS)

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| K-01 | KDS theo trạm: thẻ theo lượt gọi, cũ nhất lên đầu | BE+FE | S-01 (hđ), A-04 | Ghi chú tô nổi; thẻ quá ngưỡng đổi màu |
| K-02 | Chuyển món/cả thẻ Đang làm → Sẵn sàng + Hoàn tác 10 giây | BE+FE | K-01 | |
| K-03 | Chế độ gộp món ("Phở bò × 7") | FE | K-01 | Tính từ dữ liệu sẵn có, test unit |

### Làn G — Gọi nhân viên · Bảng: `service_requests`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| G-01 | Khách gọi phục vụ / xin thêm đồ / khác | BE+FE | F-01 | Mỗi loại 1 yêu cầu mở/bàn; chống spam 30 giây; rate limit |
| G-02 | Nhân viên nhận và xử lý yêu cầu | BE+FE | G-01 | Ghi `handled_by`; bàn nhấp nháy trên sơ đồ khi có S-06 |

### Làn RT — Thời gian thực

Có thể bắt đầu ngay sau N-03; mỗi hạng mục chỉ thêm sự kiện vào tính năng đã có.

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| RT-01 | Kênh + ủy quyền trong `channels.rs` | BE | N-03, A-02 | `branch.{id}.service`, `branch.{id}.kitchen`, `user.{id}` theo vai trò và chi nhánh; test từ chối chi nhánh khác |
| RT-02 | Composable Echo dùng chung: trạng thái kết nối, tự nối lại, đồng bộ lại khi nối | FE | N-03 | Hiện "Mất kết nối" (BR-12) |
| RT-03 | Sự kiện đơn: lượt gọi mới, đã xác nhận, đổi trạng thái món, hủy món | BE+FE | RT-01, RT-02, S-01, K-01 | Trễ < 2 giây |
| RT-04 | Kênh phiên bàn `session.{token}`: trạng thái món, đóng bàn, chuyển bàn | BE+FE | RT-02, H-03 | |
| RT-05 | Kênh menu `branch.{id}.menu`: hết món, đổi giá | BE+FE | RT-02, E-06, F-02 | Menu khách cập nhật ngay (BR-01) |
| RT-06 | Âm thanh + nhắc lượt gọi chờ quá 3 phút | FE | RT-03 | Tô đỏ, nhắc lại âm thanh |
| RT-07 | Sự kiện gọi nhân viên và món sẵn sàng | BE+FE | RT-03, G-01, S-05 | |

## 7. Đợt 4 — Báo cáo, giá, món riêng

### Làn R — Báo cáo · chỉ đọc, không sở hữu bảng

"Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng. Các hạng mục độc lập với nhau, chỉ cần dữ liệu đơn (có thể dùng seeder đơn mẫu để làm trước).

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| R-00 | Seeder đơn mẫu nhiều ngày, nhiều chi nhánh | BE | H-01 | Dùng cho phát triển và test báo cáo |
| R-01 | Doanh thu theo ngày/tuần/tháng, số phiên, số món, trung bình/bàn — theo chi nhánh | BE+FE | R-00, S-04 | Manager chỉ thấy chi nhánh mình (**MVP**) |
| R-02 | Top món bán chạy / bán ế theo danh mục, khung giờ | BE+FE | R-00 | |
| R-03 | Báo cáo hủy món | BE+FE | R-00, S-03 | Ai, chi nhánh, lúc nào, lý do, giá trị |
| R-04 | Thời gian phục vụ trung bình (gọi → xác nhận → sẵn sàng → phục vụ) | BE+FE | R-00, S-05 | Cần lưu mốc thời gian từng trạng thái món |
| R-05 | Xuất CSV/Excel | BE | R-01 | File vào bucket riêng tư, tải bằng URL tạm |
| R-06 | Tổng hợp toàn chuỗi + so sánh chi nhánh (Owner) | BE+FE | R-01 | |

### Làn Q — Lịch sử giá & sửa giá hàng loạt · Bảng: `price_history`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| Q-01 | Ghi và xem lịch sử giá (chung và chi nhánh) | BE+FE | C-02, E-02 | Thời điểm, người sửa, cũ → mới |
| Q-02 | Đổi giá chung có màn xác nhận chi nhánh giữ giá riêng | BE+FE | Q-01 | BR-13: liệt kê chi nhánh không bị ảnh hưởng, cho chọn áp đè |
| Q-03 | Sửa giá hàng loạt theo % / số tiền, chọn phạm vi, xem trước | BE+FE | Q-01 | Làm tròn theo cấu hình |

### Làn P — Món riêng chi nhánh & duyệt · Bảng: `item_approvals`, cột `approval_status`

| Mã | Hạng mục | Phạm vi | Phụ thuộc | Tiêu chí xong |
| --- | --- | --- | --- | --- |
| P-01 | Manager tạo món riêng ở trạng thái Nháp, gửi duyệt | BE+FE | C-05, A-02 | Món riêng không hiện ở chi nhánh khác |
| P-02 | Owner duyệt / từ chối (bắt buộc lý do), Manager sửa và gửi lại | BE+FE | P-01 | Chỉ món Đã duyệt vào menu khách; ghi nhật ký |
| P-03 | Sửa món đã duyệt phải duyệt lại, khách vẫn thấy bản cũ | BE | P-02 | Thay đổi tên/giá/ảnh/mô tả lưu trong `proposed`; báo hết món không cần duyệt |
| P-04 | Thông báo Owner có món chờ duyệt, Manager nhận kết quả | BE+FE | P-02, RT-01 | Qua kênh `user.{id}` |

## 8. Giai đoạn 2 và 3 (chưa chia nhỏ)

Sẽ chia hạng mục chi tiết khi MVP chạy ổn tại chi nhánh đầu tiên.

| Giai đoạn | Tính năng | Ghi chú phụ thuộc |
| --- | --- | --- |
| 2 | Sao chép chi nhánh (ghi đè menu, khu vực, cấu hình) | Làn B, D, E |
| 2 | In phiếu bếp máy in nhiệt | Làn K |
| 2 | Menu 2 ngôn ngữ (Việt/Anh) | Làn C, F — cần thêm cột tên/mô tả tiếng Anh |
| 2 | Báo cáo so sánh chi nhánh đầy đủ | R-06 |
| 3 | Combo & khuyến mãi theo giờ/chi nhánh | Làn C, E, H |
| 3 | Tích điểm khách hàng | Cần định danh khách — ngoài mô hình hiện tại |
| 3 | Mang đi, đặt trước | Cần luồng đơn không gắn bàn |

## 9. Gợi ý phân công khi có 3–4 người

| Người | Đợt 0 | Đợt 1 | Đợt 2 | Đợt 3 | Đợt 4 |
| --- | --- | --- | --- | --- | --- |
| 1 (BE nặng) | N-04, N-05 | A-01, A-02, B-02, B-03 | E-01…E-06 | H-01, S-01…S-04 | P-01…P-03 |
| 2 (BE + hạ tầng) | N-01, N-02, N-03, N-07 | C-01…C-05 | F-01, E-07 | RT-01, RT-03…RT-05, G-01 | R-00…R-04 |
| 3 (FE) | N-06, N-08 | A-03, D-01…D-05 | F-02…F-06 | H-02…H-05, K-01…K-03 | Q-01…Q-03 |
| 4 (FE + vận hành) | — | A-04, B-01, B-04 | C-06…C-08, E-03 (FE) | S-05…S-10, RT-02, RT-06 | R-05, R-06, P-04 |
