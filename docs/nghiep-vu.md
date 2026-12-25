# Nghiệp vụ Sora Restaurant — App thực đơn QR

Cập nhật: 06/12/2026

## Mục lục nhanh (đọc đoạn liên quan, không cần đọc cả file)

| Mục | Nội dung | Dòng |
|-----|----------|------|
| 1 | Tổng quan | 21 |
| 2 | Vai trò & phân quyền | 38 |
| 3 | Luồng nghiệp vụ của khách | 52 |
| 4 | Quản lý thực đơn (chủ quán) | 91 |
| 5 | Quản lý bàn & mã QR | 167 |
| 6 | Xử lý đơn | 180 |
| 7 | Quy tắc nghiệp vụ & tình huống biên (BR-01..BR-17) | 240 |
| 8 | Mô hình dữ liệu | 264 |
| 9 | Báo cáo & lộ trình | 293 |

Khi viết spec/plan cho một hạng mục lộ trình, chỉ đọc mục được nhắc trong mô tả hạng mục (ví dụ chỉ mục 6 + BR-03, BR-11) — không đọc toàn bộ file trừ khi hạng mục chạm nhiều mục cùng lúc.

## 1. Tổng quan

Sora Restaurant là app web cho phép khách ngồi tại bàn quét mã QR để xem thực đơn và tự gọi món trên điện thoại, không cần cài app; chủ quán tự cập nhật món, giá, tình trạng hết món cho một hoặc nhiều chi nhánh/cửa hàng, và thay đổi hiển thị cho khách ngay lập tức.

**Mục tiêu**

- Giảm thời gian chờ nhân viên đưa menu và ghi order; giảm sai sót khi ghi món.
- Chủ quán đổi giá, thêm món, báo hết món trong vài giây, không phải in lại menu giấy.
- Đơn đi thẳng xuống bếp/quầy theo bàn, có trạng thái rõ ràng.

**Phạm vi MVP**

- Trong phạm vi: menu số theo bàn, giỏ hàng, gửi đơn, gọi thêm món, gọi nhân viên; trang quản trị menu, giá, bàn, QR, đơn; màn hình bếp; báo cáo bán hàng cơ bản; **đa chi nhánh/cửa hàng** dưới một thương hiệu (menu chung, giá và tình trạng món riêng từng chi nhánh, báo cáo theo chi nhánh).
- Ngoài phạm vi MVP (giai đoạn sau): mang đi đặt trước, tích điểm, in phiếu bếp qua máy in nhiệt, menu 2 ngôn ngữ.

**Đối tượng dùng**: hệ thống nội bộ cho chuỗi quán của chúng ta (một thương hiệu, nhiều chi nhánh, 5–50 bàn mỗi điểm), không bán dạng SaaS cho thương hiệu khác; khách dùng điện thoại bất kỳ có camera và trình duyệt.

## 2. Vai trò & phân quyền

Có 5 vai trò, phân quyền theo phạm vi thương hiệu hoặc chi nhánh; khách không cần đăng nhập, mọi vai trò nội bộ đăng nhập bằng số điện thoại/email + mật khẩu.

| Vai trò | Phạm vi | Được làm | Không được làm |
| --- | --- | --- | --- |
| Chủ chuỗi (Owner) | Mọi chi nhánh | Toàn quyền: tạo/đóng chi nhánh, menu chung, giá chung và giá chi nhánh, **duyệt món riêng của chi nhánh**, bàn, QR, nhân viên, cài đặt, báo cáo tổng hợp | — |
| Quản lý chi nhánh (Manager) | Chi nhánh được giao (1 hoặc nhiều) | Giá và tình trạng món tại chi nhánh, **đề xuất món riêng** (chỉ lên menu sau khi Owner duyệt), bàn & QR, nhân viên chi nhánh, xử lý đơn, hủy món, báo cáo chi nhánh | Sửa menu chung, tự đưa món mới lên menu, xem chi nhánh khác, cài đặt chuỗi |
| Nhân viên phục vụ (Staff) | 1 chi nhánh | Xem & xác nhận đơn, phục vụ, nhận yêu cầu gọi nhân viên, đóng bàn khi khách về, báo hết món | Sửa giá, sửa menu, xem báo cáo |
| Bếp / Bar (Kitchen) | 1 chi nhánh, 1 trạm | Xem món cần làm theo trạm, đổi trạng thái món: đang làm → xong; báo hết món | Mọi thứ khác |
| Khách (Guest) | Bàn đã quét | Xem menu của chi nhánh đó, gọi món cho bàn đã quét, xem đơn của bàn, gọi nhân viên | Xem bàn khác, sửa đơn đã được bếp nhận |

Nhân viên và bếp làm việc tại 1 chi nhánh mỗi lần đăng nhập (chọn chi nhánh nếu được giao nhiều). Mọi thao tác sửa giá, hủy món, đóng bàn đều ghi nhật ký (ai, chi nhánh nào, lúc nào, giá trị cũ → mới).

## 3. Luồng nghiệp vụ của khách

Khách quét QR → vào thẳng menu của đúng chi nhánh và đúng bàn → chọn món → gửi đơn → theo dõi → gọi thêm hoặc gọi nhân viên; không đăng ký, không cài app.

1. **Quét QR tại bàn**
    - QR chứa URL dạng `https://<tên-miền>/m/<mã-chi-nhánh>/<token-bàn>`; token ngẫu nhiên, không đoán được (không dùng số bàn trần).
    - Hệ thống kiểm tra: thương hiệu và chi nhánh đang hoạt động, token hợp lệ và thuộc đúng chi nhánh, bàn đang bật. Sai → trang báo lỗi thân thiện “Mã QR không còn hiệu lực, vui lòng gọi nhân viên”.
    - Nếu bàn chưa có phiên (session) đang mở → tạo phiên mới; nếu đã có → khách tham gia phiên đó (nhiều người cùng bàn gọi chung).
    - Ngoài giờ mở cửa của chi nhánh: vẫn xem menu, nút gọi món bị khóa, hiện giờ mở cửa.
2. **Xem thực đơn**
    - Đầu trang: logo thương hiệu, tên chi nhánh, số bàn, giờ mở cửa, ghi chú (Wi-Fi, thông báo).
    - Menu hiển thị là menu của chi nhánh: món chung của thương hiệu được bật tại chi nhánh + món riêng của chi nhánh, với giá và tình trạng của chi nhánh đó (mục 4.7).
    - Thanh danh mục dính trên cùng, cuộn tới danh mục khi bấm; ô tìm kiếm theo tên món (bỏ dấu vẫn tìm được: “bun bo” → “Bún bò”).
    - Mỗi món: ảnh, tên, mô tả ngắn, giá, nhãn (Món mới, Bán chạy, Cay, Chay). Món hết hiện mờ + nhãn “Tạm hết”, không thêm vào giỏ được. Món ẩn thì không hiện.
    - Món ngoài khung giờ bán (vd. bữa sáng 6h–10h) hiện “Bán từ 6:00” và không gọi được.
3. **Chọn món & tùy chọn**
    - Bấm món → mở chi tiết: chọn biến thể (size Nhỏ/Vừa/Lớn — chọn 1, bắt buộc), topping/thêm (chọn nhiều, mỗi cái có giá cộng thêm), ghi chú tự do (“ít cay”, “không hành”, tối đa 200 ký tự), số lượng.
    - Giá dòng = (giá biến thể + tổng giá topping) × số lượng, cập nhật ngay khi đổi lựa chọn.
    - Cùng món + cùng tùy chọn + cùng ghi chú → gộp dòng, cộng số lượng; khác bất kỳ thứ gì → dòng riêng.
4. **Giỏ hàng**
    - Giỏ lưu trên máy khách (theo phiên bàn), mất mạng hoặc tải lại trang không mất.
    - Sửa số lượng, xóa dòng, sửa ghi chú; hiện tổng tiền các món trong giỏ.
    - Giỏ của mỗi người là riêng; chỉ khi gửi mới gộp vào đơn chung của bàn.
5. **Gửi đơn (gọi món)**
    - Bấm “Gửi đơn” → màn xác nhận tóm tắt món + tổng → xác nhận.
    - Server kiểm tra lại từng món theo chi nhánh của bàn: còn bán, đúng khung giờ, giá hiện tại. Giá luôn lấy từ server, không tin giá từ máy khách.
    - Có món vừa hết hoặc đổi giá → không gửi, báo rõ món nào, khách chỉnh rồi gửi lại.
    - Thành công → tạo 1 “lượt gọi” (order batch) trong phiên bàn, trạng thái Chờ xác nhận, giỏ được xóa, nhân viên chi nhánh nhận thông báo.
    - Chống gửi trùng: mỗi lần gửi kèm khóa idempotency; bấm 2 lần chỉ tạo 1 đơn.
6. **Theo dõi & gọi thêm**
    - Trang “Đơn của bàn”: tất cả lượt gọi trong phiên, trạng thái từng món (Chờ xác nhận / Đang làm / Sẵn sàng / Đã phục vụ / Đã hủy), tổng tiền các món đã gọi để khách tham khảo; cập nhật thời gian thực.
    - Khách được tự hủy món khi món còn Chờ xác nhận; từ Đang làm trở đi phải nhờ nhân viên.
    - Gọi thêm món không giới hạn số lượt cho tới khi bàn đóng.
7. **Gọi nhân viên**
    - Nút nhanh: “Gọi phục vụ”, “Xin thêm đá/khăn/chén”, “Khác” (ghi chú). Mỗi loại chỉ 1 yêu cầu đang mở/bàn, chống spam 30 giây.
8. **Kết thúc phiên**
    - Khi khách rời bàn, nhân viên bấm “Đóng bàn” → phiên chuyển Đã đóng, không gọi thêm được.
    - Trang khách đang mở hiện “Cảm ơn quý khách”; lần quét sau tạo phiên mới cho khách mới.

## 4. Quản lý thực đơn (chủ quán)

Chủ quán tự sửa món và giá trên trang quản trị (dùng tốt trên điện thoại); bấm Lưu là khách thấy ngay, không cần duyệt.

**4.1 Danh mục**

- Thêm / sửa tên / ẩn / xóa danh mục; kéo thả để sắp thứ tự hiển thị.
- Không xóa được danh mục còn món — phải chuyển hoặc xóa món trước.
- Khung giờ hiển thị tùy chọn cho cả danh mục (vd. "Bữa sáng" 6:00–10:00); giờ bắt đầu lớn hơn giờ kết thúc nghĩa là qua nửa đêm. Tên 1–60 ký tự, không trùng giữa các danh mục chưa xóa; xóa danh mục là xóa mềm.
- Màn quản trị `/admin/menu/categories` (chỉ Owner): danh sách, thêm/sửa, ẩn/hiện nhanh, xóa có xác nhận; kéo tay cầm ⠿ (chuột, cảm ứng hoặc phím mũi tên) để sắp thứ tự.

**4.2 Món ăn**

| Trường | Bắt buộc | Quy tắc |
| --- | --- | --- |
| Tên món | Có | 1–80 ký tự, không trùng trong cùng danh mục |
| Danh mục | Có | Một món thuộc 1 danh mục |
| Giá (VNĐ) | Có | Số nguyên ≥ 0, làm tròn tới 1.000 đ (cấu hình được); 0 = món tặng kèm |
| Giá gốc (gạch ngang) | Không | Phải lớn hơn giá bán; dùng để hiện khuyến mãi |
| Ảnh | Không | JPG/PNG/WebP ≤ 5 MB, tự nén về ≤ 300 KB, cắt vuông; lưu URL ảnh công khai (`image_url`) ≤ 500 ký tự, phải là `http://`/`https://` |
| Mô tả | Không | ≤ 300 ký tự |
| Nhãn | Không | Món mới, Bán chạy, Cay, Chay, Đặc biệt |
| Trạm chế biến | Có | Bếp / Bar / Quầy — quyết định món hiện ở màn hình bếp nào |
| Trạng thái | Có | Đang bán · Tạm hết · Ẩn |
| Khung giờ bán | Không | Mặc định theo danh mục / cả ngày |

- API (C-04): `POST /menu/items`, `GET|PUT /menu/items/{id}`, chỉ Owner. PUT sửa từng phần, kiểm trên dữ liệu đã gộp; giá phải là số nguyên JSON, làm tròn nửa lên tới 1.000 đ; giá gốc làm tròn cùng bước và phải lớn hơn giá bán; tên so trùng không phân biệt hoa thường trong cùng danh mục (bỏ qua món đã xóa); trạng thái mặc định Đang bán. Ghi nhật ký `menu_item.create/update`. Ảnh (C-08, trường `image_url`): URL `http://`/`https://` ≤ 500 ký tự (cắt khoảng trắng), `null` hoặc chuỗi rỗng = xóa ảnh, không gửi khi PUT = giữ nguyên, nhân bản chép ảnh; trả `image_url` (chuỗi hoặc `null`) trong API món và menu khách.
- Sắp thứ tự món trong danh mục bằng kéo thả; nhân bản món để tạo nhanh món tương tự.
- Xóa món = xóa mềm (ẩn khỏi menu, giữ trong lịch sử đơn và báo cáo).

**4.3 Biến thể & tùy chọn thêm**

- Nhóm tùy chọn gắn vào món, mỗi nhóm có: tên, kiểu chọn (1 hoặc nhiều), bắt buộc hay không, số lượng chọn tối đa.
- Mỗi lựa chọn có giá cộng thêm (có thể 0) và trạng thái hết riêng (vd. hết trân châu nhưng trà sữa vẫn bán).
- Nhóm tùy chọn dùng chung được cho nhiều món (vd. "Mức đường", "Mức đá").

**4.4 Báo hết món nhanh**

- Màn hình riêng liệt kê toàn bộ món với một công tắc Đang bán / Tạm hết; nhân viên và bếp cũng bật/tắt được.
- Tùy chọn "Tự mở bán lại vào đầu ngày mai" để không quên bật lại: cờ `reopen_next_day` đi kèm lúc báo hết; job chạy lúc 00:00 giờ VN (17:00 UTC) mở bán lại mọi món có cờ rồi xóa cờ. Mở bán lại thủ công cũng xóa cờ.

**4.5 Sửa giá**

- Giá mới áp dụng cho các lượt gọi gửi sau thời điểm lưu; món đã gửi giữ nguyên giá lúc gọi (đơn lưu ảnh chụp giá — snapshot).
- Khách đang để món trong giỏ sẽ được báo "Giá đã thay đổi" khi gửi đơn.
- Lưu lịch sử giá: thời điểm, người sửa, giá cũ → mới.
- Sửa giá hàng loạt: tăng/giảm theo % hoặc số tiền cho cả danh mục, có màn xem trước trước khi áp dụng.

**4.6 Thông tin thương hiệu & chi nhánh**

- Thương hiệu: tên, logo, ảnh bìa, màu chủ đạo dùng chung cho mọi chi nhánh.
  - API (B-01): `GET /api/brand` công khai (chưa có bản ghi thì các trường trống); `PUT /brand` chỉ Owner (session + CSRF), thay toàn bộ 4 trường. Tên bắt buộc ≤ 100 ký tự; màu dạng `#RRGGBB`; logo/ảnh bìa ≤ 500 ký tự, rỗng = xóa. Luôn một bản ghi.
  - Màn quản trị (B-02): `/admin/brand`, chỉ Owner thấy mục menu và vào được (vai trò khác bị chuyển về `/admin`); form tên, màu (ô chọn màu + mã `#RRGGBB`), logo, ảnh bìa (tải bằng N-23), bản xem trước; kiểm tra phía client cùng luật B-01, lỗi 422 hiện dưới đúng ô.
- Từng chi nhánh: tên, địa chỉ, số điện thoại, giờ mở cửa theo thứ trong tuần, ngày nghỉ, thông báo đầu menu.
  - API (B-03, nhóm web: session + CSRF): `GET /branches` (Owner: tất cả; Manager: chi nhánh được giao; Staff/Kitchen 403), `GET /branches/{id}` (Manager chỉ chi nhánh được giao), `POST /branches` và `PUT /branches/{id}` chỉ Owner (thay `code, name, address, phone`). Mã chi nhánh duy nhất, 3–50 ký tự, chỉ `a-z 0-9 -`, không bắt đầu/kết thúc bằng `-` (an toàn cho URL); tên bắt buộc ≤ 100; địa chỉ ≤ 255; SĐT 8–15 chữ số (cho phép `+` đầu). Chi nhánh mới: active, tự xác nhận tắt, cho gọi món bật. Ghi nhật ký `branch.create`/`branch.update`.
  - Màn quản trị (B-04): `/admin/branches` cho Owner/Manager (Staff/Kitchen bị chuyển về `/admin`); danh sách mã, tên, địa chỉ, SĐT, trạng thái; chỉ Owner thấy nút Thêm/Sửa (hộp thoại, lỗi 422 hiện dưới đúng ô). Manager chỉ xem chi nhánh được giao.
  - Giờ mở cửa (B-05, hàm `services::opening_hours`: `is_open`, `next_open`, `status`): tính theo giờ Việt Nam (UTC+7), khoảng mở `[bắt đầu, kết thúc)`. `opening_hours` (JSON) là object khóa `mon…sun`, mỗi khóa là mảng ca `{"open":"HH:MM","close":"HH:MM"}`; `close <= open` = ca qua nửa đêm (thuộc ngày bắt đầu), khóa thiếu/mảng rỗng = nghỉ cả ngày, NULL = chưa cấu hình = mở cả ngày. `holidays` (JSON) là mảng `"YYYY-MM-DD"` đóng cả ngày. Chi nhánh `paused`/`closed` luôn đóng. Giờ mở tiếp theo tìm trong 14 ngày, không có thì trống. Dữ liệu hỏng bị bỏ qua, không gây lỗi.
  - API cấu hình (B-06): `GET /branches/{id}/hours` (Owner, Manager chi nhánh được giao) trả `opening_hours`, `holidays`, `open`, `next_open`; `PUT /branches/{id}/hours` chỉ Owner, thay cả hai trường (`opening_hours: null` = mở cả ngày). Mỗi ca `HH:MM`, `open` khác `close`, tối đa 4 ca/ngày, ca cùng ngày không chồng nhau; lưu luôn đủ 7 khóa, ca sắp theo giờ mở; ngày nghỉ bỏ trùng, sắp tăng dần, tối đa 400. Lỗi 422 theo khóa `opening_hours.<thứ>`/`holidays`. Ghi nhật ký `branch.hours.update`. Màn `/admin/branches` có nút "Giờ mở cửa" mở hộp thoại (Owner sửa, Manager chỉ xem).
- Nhân viên: màn danh sách (A-10) `/admin/staff` cho Owner/Manager — lọc vai trò, chi nhánh, trạng thái, tìm theo tên/email/điện thoại, phân trang; Staff/Kitchen không vào được. Thêm/sửa/khóa ở A-11.
- Cấu hình theo chi nhánh: bật/tắt cho khách tự gọi món (tắt = menu chỉ để xem), tự động xác nhận đơn, ngưỡng cảnh báo bếp.
  - API (B-07): `GET /branches/{id}/settings` (Owner, Manager chi nhánh được giao) trả `ordering_enabled`, `auto_confirm`, `kitchen_alert_minutes`; `PUT /branches/{id}/settings` chỉ Owner, thay cả ba trường cùng lúc (gửi thiếu trường nào cũng bị 422, tránh hiểu sai trạng thái đang có). Ngưỡng cảnh báo bếp là số nguyên 1–240 phút, mặc định 15. Ghi nhật ký `branch.settings.update`. Việc dùng `ordering_enabled`/`auto_confirm` để chặn gọi món/bỏ xác nhận và dùng ngưỡng để đổi màu thẻ đơn bếp (K-05) nằm ở các hạng mục khác, B-07 chỉ lưu cấu hình.
  - Màn `/admin/branches` có nút "Vận hành" mở hộp thoại 2 lựa chọn bật/tắt + 1 ô số; Owner sửa, Manager chỉ xem.
  - Ngưỡng cảnh báo bếp cho màn KDS (K-05): `GET /branches/{id}/kitchen/settings` (Owner/Manager/Kitchen, chi nhánh được giao) chỉ trả `kitchen_alert_minutes`; thẻ KDS có thời gian chờ từ ngưỡng trở lên đổi màu cảnh báo, không đọc được ngưỡng thì dùng mặc định 15.

**4.7 Đa chi nhánh / cửa hàng**

Một thương hiệu có nhiều chi nhánh; menu soạn một lần ở cấp thương hiệu, mỗi chi nhánh chỉnh phần khác biệt của mình.

- **Menu chung**: danh mục, món, tùy chọn, ảnh, mô tả, giá chuẩn do Owner quản lý; sửa một lần áp dụng cho mọi chi nhánh đang bán món đó.
- **Ghi đè theo chi nhánh**: bật/tắt bán món tại chi nhánh, giá riêng, trạng thái Tạm hết riêng, khung giờ bán riêng, hết tùy chọn riêng (vd. chi nhánh A hết trân châu).
  - Khung giờ bán riêng (E-09): `GET /branches/{branch}/item-hours` liệt kê món đang dùng khung giờ riêng (kèm khung giờ món chung); `PUT /branches/{branch}/item-hours/{item}` body `{ "time_from": "HH:MM", "time_to": "HH:MM" }` đặt khung giờ riêng (cùng luật món chung: đủ hai đầu, khác nhau, bắt đầu > kết thúc là qua nửa đêm; 422 theo `time_from`/`time_to`); `DELETE /branches/{branch}/item-hours/{item}` trở về khung giờ chung. Quyền Owner/Manager chi nhánh được giao; ghi nhật ký `branch_item.hours`. Khung giờ hiệu lực = riêng chi nhánh nếu có, không thì khung giờ món chung; dùng cho menu khách và kiểm tra khi gửi đơn (BR-08). Màn `/admin/menu/branch` có nút "Đặt khung giờ riêng"/"Trở về khung giờ chung".
- **Món riêng chi nhánh**: Manager đề xuất món chỉ bán tại chi nhánh mình (đặc sản địa phương), không hiện ở chi nhánh khác. Món phải được Owner duyệt mới lên menu: Nháp → Chờ duyệt → Đã duyệt (hiện cho khách) hoặc Từ chối (bắt buộc lý do, Manager sửa rồi gửi lại). Owner nhận thông báo khi có món chờ duyệt. Sửa tên, giá, ảnh, mô tả của món đã duyệt cũng phải duyệt lại; trong lúc chờ, khách vẫn thấy bản đã duyệt. Báo hết/mở bán lại món riêng không cần duyệt.
  - API (P-02, Owner/Manager chi nhánh được giao): `GET /branches/{branch}/own-items` (kèm `approval_status`, `reject_reason`); `POST` tạo Nháp (trường và luật như món chung, dùng danh mục của menu chung); `PUT /branches/{branch}/own-items/{id}` sửa; `POST .../{id}/submit` gửi duyệt. Chỉ sửa/gửi được món Nháp hoặc Từ chối, trạng thái khác trả 409. Món riêng không trùng tên món chung hay món riêng cùng chi nhánh trong danh mục. Ghi nhật ký `own_item.create/update/submit`.
  - API (P-04, chỉ Owner): `POST /branches/{branch}/own-items/{id}/approve` và `.../reject` body `{ "reason" }` (bắt buộc, ≤ 500 ký tự, 422 theo `reason`). Chỉ quyết định được món Chờ duyệt (khác trạng thái trả 409); duyệt sẽ kiểm lại luật món (422 nếu vừa trùng tên món chung). Ghi nhật ký `own_item.approve/reject`.
  - Sửa món riêng **đã duyệt** (P-07): sửa tên/giá/giá so sánh/mô tả/ảnh/nhãn/trạm/khung giờ không ghi đè ngay bản khách đang thấy — lưu thành một đề xuất (`edit_pending = true` trong API, tái dùng bảng `item_approvals`), `approval_status` giữ nguyên `approved` nên khách không mất món khỏi menu trong lúc chờ. Đang có một đề xuất chờ duyệt thì chưa gửi thêm được (409). Owner duyệt (`.../approve`, không body) áp giá trị đề xuất vào món, vẫn ở trạng thái `approved`; từ chối (`.../reject`) giữ nguyên giá trị cũ, trả `reject_reason` cho lần đề xuất đó. Báo hết/mở bán lại (`PATCH .../own-items/{id}/status`, body `{ "status" }`) luôn áp dụng ngay, không qua bước duyệt này, kể cả khi đang có đề xuất sửa chờ duyệt.
  - Màn quản trị `/admin/menu/own-items` (P-03, Owner/Manager): danh sách món riêng kèm trạng thái và lý do từ chối; tạo, sửa và gửi duyệt món Nháp/Từ chối. Để chọn danh mục, Manager được đọc `GET /menu/categories` (ghi danh mục vẫn chỉ Owner).
- **Giá hiệu lực** = giá riêng của chi nhánh nếu có, ngược lại là giá chung. Đổi giá chung không ghi đè các chi nhánh đã đặt giá riêng; trang quản trị hiện rõ chi nhánh nào đang dùng giá riêng và cho “Trở về giá chung”.
- **Món mới trong menu chung**: Owner chọn áp dụng cho tất cả chi nhánh hay một số chi nhánh; mặc định tất cả. API (C-16): `POST /menu/items` nhận thêm `branch_ids` tùy chọn (mảng id chi nhánh; vắng/`null` = tất cả); chi nhánh hiện có không được chọn nhận ghi đè `branch_item_overrides.enabled = false`; mảng rỗng/id không tồn tại → 422 `branch_ids`.
- **Đổi giá hàng loạt** chọn được phạm vi: giá chung, hoặc giá riêng của một/nhiều chi nhánh.
- **Sao chép chi nhánh**: tạo chi nhánh mới từ chi nhánh có sẵn (ghi đè menu, khu vực, cấu hình), rồi chỉnh sửa.
- **Tạm đóng chi nhánh**: mọi QR của chi nhánh đó hiện thông báo tạm nghỉ, dữ liệu giữ nguyên.

## 5. Quản lý bàn & mã QR

Mỗi bàn có một mã QR cố định in sẵn; đơn gắn đúng bàn nhờ token trong QR, khách không phải chọn bàn.

- **Khu vực & bàn** (theo chi nhánh): tạo khu vực (Tầng 1, Sân vườn, Phòng VIP); tạo bàn lẻ hoặc hàng loạt (vd. B01–B20); mỗi bàn có tên, khu vực, số ghế, trạng thái bật/tắt. Tên bàn chỉ cần không trùng trong cùng chi nhánh.
- **Sinh QR**: mỗi bàn một token ngẫu nhiên (≥ 12 ký tự), gắn cố định với chi nhánh. Tải về PNG/SVG từng bàn hoặc PDF in hàng loạt theo chi nhánh (mẫu standee A6 có logo, tên chi nhánh, tên bàn, dòng hướng dẫn "Quét để xem menu & gọi món").
- **Đổi QR (thu hồi)**: tạo token mới khi QR bị lạm dụng (chụp về nhà gọi bậy); token cũ hết hiệu lực ngay. Phải in lại QR.
- **QR chung của chi nhánh** (tùy chọn): dán cửa ra vào, chỉ để xem menu, không gọi món được. URL dạng `https://<tên-miền>/m/b/<mã-chi-nhánh>` (không có token bàn); trang chỉ xem hiển thị thực đơn hiệu lực của chi nhánh (giá, tình trạng hết món, món ẩn), không có giỏ hàng/nút gọi món/gọi nhân viên và không tạo phiên bàn. Chi nhánh tạm đóng → trang "Quán đang tạm nghỉ"; mã chi nhánh không tồn tại → trang "Mã QR không còn hiệu lực". API công khai `GET /api/customer/branches/{code}/menu` trả `{branch: {id, code, name}, categories}` (404 `invalid_branch_code`, 409 `branch_unavailable`). Màn bàn (`/admin/tables`) có nút "Tải QR chi nhánh PNG/SVG" (`qr-chi-nhanh.png|svg`) cho chi nhánh đang chọn.
- **Sơ đồ bàn trực tiếp** (cho nhân viên chi nhánh): lưới bàn theo khu vực, màu theo trạng thái — Trống · Có khách · Có món chờ xác nhận · Gọi nhân viên; kèm thời gian ngồi và tổng tiền món đã gọi.
- **Thao tác trên bàn**: mở bàn thủ công (nhân viên gọi hộ khách không dùng điện thoại), chuyển bàn, gộp bàn, đóng bàn.
    - Chuyển bàn: chuyển toàn bộ phiên sang bàn đang trống cùng chi nhánh; khách đang mở trang ở bàn cũ được báo và chuyển theo.
    - Gộp bàn: các phiên gộp thành 1 phiên; QR của các bàn đều vào cùng phiên. Không chuyển/gộp bàn giữa hai chi nhánh.

## 6. Xử lý đơn

Đơn đi theo từng món: nhân viên xác nhận lượt gọi, món tự chia về đúng màn hình Bếp hoặc Bar, bếp bấm xong, nhân viên bưng ra và đánh dấu đã phục vụ.

```mermaid
stateDiagram-v2
    direction LR
    state "Trạng thái từng món" as item {
        [*] --> ChoXacNhan
        ChoXacNhan: Chờ xác nhận
        DangLam: Đang làm
        SanSang: Sẵn sàng
        DaPhucVu: Đã phục vụ
        DaHuy: Đã hủy
        ChoXacNhan --> DangLam: NV xác nhận
        DangLam --> SanSang: Bếp làm xong
        SanSang --> DaPhucVu: Bưng ra bàn
        ChoXacNhan --> DaHuy: khách hoặc NV hủy
        DangLam --> DaHuy: NV hủy, ghi lý do
    }
    state "Phiên bàn" as session {
        [*] --> DangMo
        DangMo: Đang mở
        DaDong: Đã đóng
        DangMo --> DaDong: NV đóng bàn khi khách về
    }
```

Món hủy không tính vào tổng nhưng vẫn lưu kèm người hủy và lý do. Sau khi phiên Đã đóng, lần quét QR tiếp theo mở phiên mới. Mọi đơn, KDS và thông báo chỉ trong phạm vi chi nhánh của bàn.

**Xác nhận đơn**

- Chế độ mặc định: nhân viên xác nhận từng lượt gọi trước khi xuống bếp (chặn khách gọi đùa). Chủ quán có thể bật **Tự động xác nhận** để đơn xuống bếp ngay (món vào thẳng Đang làm, khách không tự hủy được nữa).
- Lượt gọi chờ quá 3 phút chưa xác nhận → nhắc lại bằng âm thanh và tô đỏ trên màn hình nhân viên.
- Nhân viên có thể sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú) và thêm món hộ khách.

**Màn hình bếp (KDS)**

- Mỗi trạm (Bếp, Bar) chỉ thấy món thuộc trạm mình; thẻ theo lượt gọi: số bàn, giờ gọi, thời gian đã chờ, món + tùy chọn + ghi chú (ghi chú tô nổi).
- Sắp xếp cũ nhất lên đầu; thẻ quá 15 phút đổi màu cảnh báo (ngưỡng cấu hình được).
- Bấm từng món hoặc cả thẻ để chuyển Đang làm → Sẵn sàng; có nút Hoàn tác trong 10 giây.
- Chế độ gộp món: "Phở bò × 7" tổng hợp từ nhiều bàn để bếp nấu theo mẻ.

**Thông báo thời gian thực**

| Sự kiện | Ai nhận | Cách báo |
| --- | --- | --- |
| Lượt gọi mới | Nhân viên phục vụ của chi nhánh | Âm thanh + thẻ trên sơ đồ bàn |
| Lượt gọi được xác nhận | Bếp/Bar liên quan của chi nhánh | Thẻ mới trên KDS + âm thanh |
| Món sẵn sàng | Nhân viên phục vụ | Danh sách "Chờ bưng" |
| Gọi nhân viên | Nhân viên phục vụ | Âm thanh + bàn nhấp nháy |
| Đổi trạng thái món, hủy món, đóng bàn | Khách tại bàn | Cập nhật trang "Đơn của bàn" |
| Món vừa báo hết hoặc đổi giá | Mọi khách đang xem menu của chi nhánh đó | Món cập nhật ngay trên menu |

**Đóng bàn**

- Nhân viên đóng bàn khi khách rời đi; phiên lưu lại toàn bộ món đã gọi, món hủy và tổng tiền các món đã phục vụ.
- Bàn còn món Chờ xác nhận hoặc Đang làm → cảnh báo, nhân viên phải xác nhận lại hoặc hủy các món đó trước.
- Mở lại phiên vừa đóng nhầm: trong 10 phút, chỉ Manager/Owner, ghi nhật ký.

## 7. Quy tắc nghiệp vụ & tình huống biên

Nguyên tắc chung: giá và tình trạng món luôn lấy từ server tại thời điểm gửi; mọi thay đổi giá và hủy món đều có người chịu trách nhiệm và để lại dấu vết.

| Mã | Tình huống | Xử lý |
| --- | --- | --- |
| BR-01 | Món hết giữa lúc khách đang chọn | Menu cập nhật thời gian thực; nếu đã nằm trong giỏ, khi gửi báo "Món X vừa hết" và cho bỏ món đó |
| BR-02 | Đổi giá khi khách đã có món trong giỏ | Khi gửi báo giá mới, khách xác nhận lại; món đã gửi giữ giá cũ |
| BR-03 | Khách bấm Gửi nhiều lần / mạng chập chờn | Khóa idempotency theo lượt gửi; server chỉ tạo 1 lượt gọi |
| BR-04 | Ai đó chụp QR về nhà rồi gọi bậy | Bước xác nhận của nhân viên chặn; tùy chọn chỉ cho gọi khi bàn đã được mở; có thể đổi QR |
| BR-05 | Nhiều người cùng bàn gọi cùng lúc | Mỗi người giỏ riêng, gửi thành các lượt gọi riêng trong cùng phiên |
| BR-06 | Khách còn mở trang sau khi bàn đã đóng | Trang hiện "Cảm ơn quý khách", không gọi được; quét lại QR mới tạo phiên mới |
| BR-07 | Ngoài giờ mở cửa / ngày nghỉ của chi nhánh | Menu chỉ xem; nút gọi món khóa, hiện giờ mở cửa tiếp theo |
| BR-08 | Món có khung giờ bán | Ngoài khung giờ: hiện nhưng không gọi được, ghi "Bán từ 6:00" |
| BR-09 | Hủy món đã nấu | Chỉ Manager/Owner; bắt buộc lý do (khách đổi ý, làm sai, hết nguyên liệu); tính vào báo cáo hủy |
| BR-10 | Xóa món / danh mục đang có trong phiên chưa đóng | Cho xóa mềm; phiên đang mở vẫn hiện tên và giá cũ |
| BR-11 | Phiên bàn mở quá lâu không hoạt động | Sau 6 giờ không có lượt gọi và chưa có món → tự đóng; có món → chỉ cảnh báo, không tự đóng |
| BR-12 | Khách mất mạng khi đang chọn | Giỏ lưu trên máy; trang hiện "Mất kết nối", tự kết nối lại và đồng bộ |
| BR-13 | Owner đổi giá chung khi chi nhánh đã có giá riêng | Giá riêng được giữ; màn xác nhận liệt kê các chi nhánh không bị ảnh hưởng, cho chọn áp dụng đè lên cả giá riêng |
| BR-14 | Owner xóa/ẩn món trong menu chung | Món biến mất ở mọi chi nhánh; phiên đang mở giữ nguyên món đã gọi |
| BR-15 | QR của chi nhánh A bị mang sang chi nhánh B | QR luôn mở menu và gửi đơn về chi nhánh A theo token; không suy theo vị trí |
| BR-16 | Chi nhánh tạm đóng còn phiên đang mở | Không cho tạm đóng tới khi mọi phiên đã đóng |
| BR-17 | Giới hạn mỗi lượt gọi | Tối đa 50 dòng và 99 phần/dòng; vượt → hỏi lại khách để tránh gõ nhầm |

## 8. Mô hình dữ liệu

Hệ thống dùng riêng cho một chuỗi (không phải SaaS) nên không cần cột tenant: thông tin thương hiệu là một bản ghi cấu hình duy nhất. Dữ liệu vận hành gắn `branch_id`; mọi truy vấn của Manager, Staff, Kitchen lọc theo chi nhánh được giao.

| Bảng | Trường chính | Ghi chú |
| --- | --- | --- |
| brand_settings | name, logo_url, cover_url, brand_color | 1 bản ghi duy nhất |
| branches | id, code, name, address, phone, opening_hours (JSON), holidays (JSON), ordering_enabled, auto_confirm, kitchen_alert_minutes, status | auto_confirm mặc định false; kitchen_alert_minutes mặc định 15 (1–240); status: active / paused / closed |
| users | id, name, phone/email, password_hash, role, active | role: owner / manager / staff / kitchen |
| user_branches | user_id, branch_id, station | Chi nhánh được giao; station cho vai trò bếp |
| areas | id, branch_id, name, name_key, sort | Khu vực; `name_key` = tên chữ thường, unique theo chi nhánh; xóa cứng, còn bàn thì không xóa |
| tables | id, branch_id, area_id, name, seats, qr_token (unique), active | Đổi QR = sinh token mới |
| categories | id, branch_id (null = chung), name, sort, visible, time_from, time_to | |
| menu_items | id, branch_id (null = món chung), category_id, name, description, price, compare_price, image_url, tags[], station, status, approval_status, time_from, time_to, sort, deleted_at | status: available / sold_out / hidden; approval_status chỉ cho món riêng: draft / pending / approved / rejected |
| item_approvals | id, item_id, proposed (JSON), submitted_by, submitted_at, decision, decided_by, decided_at, reject_reason | Mỗi lần gửi duyệt món riêng hoặc sửa món đã duyệt |
| branch_item_overrides | branch_id, item_id, enabled, sold_out, price, time_from, time_to | Null = dùng giá trị chung |
| option_groups | id, name, min_select, max_select | min=1 nghĩa là bắt buộc |
| options | id, group_id, name, price_delta, sold_out, sort | |
| branch_option_overrides | branch_id, option_id, sold_out | Hết tùy chọn theo chi nhánh |
| item_option_groups | item_id, group_id, sort | Nhiều-nhiều |
| table_sessions | id, branch_id, table_id, status, opened_at, closed_at, items_total, closed_by | status: open / closed / void |
| order_batches | id, session_id, idempotency_key (unique), source, status, note, created_at, confirmed_by | source: guest / staff |
| order_items | id, batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, options_snapshot (JSON), note, line_total, status, cancel_reason, cancelled_by | Snapshot để đổi giá/tên không ảnh hưởng đơn cũ |
| service_requests | id, session_id, type, note, status, created_at, handled_by | type: call_staff / need_item / other |
| price_history | id, item_id, branch_id (null = giá chung), old_price, new_price, changed_by, changed_at | |
| audit_logs | id, branch_id, user_id, action, entity, entity_id, before (JSON), after (JSON), at | Hủy món, đóng bàn, sửa menu, sửa giá, duyệt món |

Tiền lưu bằng số nguyên VNĐ (không dùng số thực). Giá hiệu lực của món tại chi nhánh = `COALESCE(override.price, menu_items.price)`; menu khách được cache theo chi nhánh và xóa cache khi menu chung hoặc ghi đè thay đổi.

## 9. Báo cáo & lộ trình

**Báo cáo (Owner/Manager)**

- Giá trị món đã phục vụ theo ngày / tuần / tháng; số phiên, số món và giá trị trung bình mỗi bàn.
- Xem theo từng chi nhánh hoặc tổng hợp toàn chuỗi; so sánh các chi nhánh cạnh nhau (Owner). Manager chỉ thấy chi nhánh mình.
- Top món bán chạy / bán ế theo số lượng và giá trị; theo danh mục, khung giờ, chi nhánh.
- Báo cáo hủy món: ai, chi nhánh nào, khi nào, lý do, giá trị. Xem theo từng chi nhánh, lọc theo ngày hủy (giờ VN), gồm món hủy của mọi phiên kể cả đang mở; món bị hủy do đóng bàn ghi người đóng và lý do "Đóng bàn" (`GET /branches/{branch}/reports/cancellations`, Owner/Manager).
- Thời gian phục vụ trung bình: từ lúc gọi → xác nhận → sẵn sàng → phục vụ, theo chi nhánh. Tính theo dòng món đã phục vụ (không nhân số lượng) của mọi phiên kể cả đang mở, lọc theo ngày phục vụ (giờ VN); dòng thiếu mốc nào thì không tính vào chặng đó (`GET /branches/{branch}/reports/service-times`, Owner/Manager).
- Xuất Excel/CSV.

Yêu cầu phi chức năng (hiệu năng, bảo mật, dữ liệu) và công nghệ sử dụng nằm ở file riêng [yeu-cau-phi-chuc-nang.md](yeu-cau-phi-chuc-nang.md). Công nghệ đã chốt: backend Laravel for Rust 0.1.6 (API), MySQL, frontend create-vue + shadcn-vue tách riêng gọi API, lưu file trên Garage (S3), thời gian thực qua Broadcasting + Reverb.

**Lộ trình**

Chia nhỏ thành hạng mục làm song song được: xem [lo-trinh.md](lo-trinh.md).

1. **MVP** — thương hiệu nhiều chi nhánh; menu chung + giá/tình trạng riêng chi nhánh; menu theo bàn, giỏ, gửi đơn, xác nhận, KDS, gọi nhân viên, đóng bàn; quản trị menu/giá/hết món, bàn/QR, nhân viên; báo cáo bán hàng ngày theo chi nhánh.
2. **Giai đoạn 2** — in phiếu bếp máy in nhiệt, menu 2 ngôn ngữ, sao chép chi nhánh, báo cáo so sánh chi nhánh đầy đủ.
3. **Giai đoạn 3** — combo & khuyến mãi theo giờ/chi nhánh, tích điểm khách hàng, mang đi đặt trước.

**Quyết định đã chốt**

- Hệ thống nội bộ cho chuỗi của chúng ta, không làm SaaS: không có đăng ký thương hiệu mới, không gói cước, không tách tenant.
- Manager chi nhánh được đề xuất món riêng, nhưng món chỉ lên menu sau khi Owner duyệt (mục 4.7).
- Mặc định nhân viên phải xác nhận từng lượt gọi trước khi xuống bếp; tùy chọn tự động xác nhận mặc định tắt cho mọi chi nhánh.
