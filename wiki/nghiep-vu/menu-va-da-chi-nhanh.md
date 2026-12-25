---
title: Quản lý thực đơn & đa chi nhánh
date: 2026-12-05
tags: [nghiep-vu, menu, da-chi-nhanh]
sources: [docs/nghiep-vu.md#4-quản-lý-thực-đơn-chủ-quán]
---

# Quản lý thực đơn & đa chi nhánh

Chủ quán tự sửa món/giá trên trang quản trị (dùng tốt trên điện thoại); bấm Lưu là khách thấy ngay, **không cần duyệt** — trừ món riêng chi nhánh (xem [[mon-rieng-va-duyet]]).

## Danh mục
- Thêm/sửa tên/ẩn/xóa, kéo thả sắp thứ tự.
- Không xóa được danh mục còn món — phải chuyển/xóa món trước.
- Khung giờ hiển thị tùy chọn cho cả danh mục (vd. "Bữa sáng" 6:00–10:00).

## Món ăn

| Trường | Bắt buộc | Quy tắc |
| --- | --- | --- |
| Tên món | Có | 1–80 ký tự, không trùng trong cùng danh mục |
| Danh mục | Có | Một món thuộc 1 danh mục |
| Giá (VNĐ) | Có | Số nguyên ≥ 0, làm tròn tới 1.000 đ (cấu hình được); 0 = món tặng kèm |
| Giá gốc (gạch ngang) | Không | Phải > giá bán; hiện khuyến mãi |
| Ảnh | Không | JPG/PNG/WebP ≤ 5 MB, tự nén ≤ 300 KB, cắt vuông |
| Mô tả | Không | ≤ 300 ký tự |
| Nhãn | Không | Món mới, Bán chạy, Cay, Chay, Đặc biệt |
| Trạm chế biến | Có | Bếp / Bar / Quầy — quyết định món hiện ở KDS nào |
| Trạng thái | Có | Đang bán · Tạm hết · Ẩn |
| Khung giờ bán | Không | Mặc định theo danh mục / cả ngày |

- Sắp thứ tự kéo thả; nhân bản món để tạo nhanh món tương tự (C-15: `POST /menu/items/{id}/duplicate`, Owner, chỉ món menu chung — xem [[mon-an-menu]]).
- Xóa món = **xóa mềm** (`deleted_at`), ẩn khỏi menu, giữ trong lịch sử đơn/báo cáo.

## Biến thể & tùy chọn thêm
- Nhóm tùy chọn (`option_groups`) gắn vào món: tên, kiểu chọn (1 hoặc nhiều — `min_select`/`max_select`), bắt buộc hay không.
- Mỗi lựa chọn (`options`) có giá cộng thêm (có thể 0) và trạng thái hết riêng (vd. hết trân châu nhưng trà sữa vẫn bán).
- Nhóm tùy chọn dùng chung cho nhiều món (vd. "Mức đường", "Mức đá").

## Báo hết món nhanh
- Màn riêng: toàn bộ món + công tắc Đang bán/Tạm hết; Staff và Kitchen cũng bật/tắt được.
- Tùy chọn "Tự mở bán lại vào đầu ngày mai".

## Sửa giá
- Giá mới áp dụng cho lượt gọi gửi **sau** thời điểm lưu; món đã gửi giữ giá cũ (đơn lưu snapshot).
- Khách đang để món trong giỏ được báo "Giá đã thay đổi" khi gửi đơn.
- Lưu `price_history`: thời điểm, người sửa, giá cũ → mới. Đọc lại qua `GET /menu-items/{id}/price-history` (Q-07), Owner/Manager xem toàn bộ, không giới hạn theo chi nhánh.
- Sửa giá hàng loạt: tăng/giảm %/số tiền cho cả danh mục, có xem trước.

## Thông tin thương hiệu & chi nhánh
- Thương hiệu (`brand_settings`, 1 bản ghi duy nhất): tên, logo, ảnh bìa, màu chủ đạo — dùng chung mọi chi nhánh.
- Chi nhánh (`branches`): tên, địa chỉ, SĐT, giờ mở cửa theo thứ, ngày nghỉ, thông báo đầu menu.
- Cấu hình theo chi nhánh: bật/tắt cho khách tự gọi món (`ordering_enabled`, tắt = menu chỉ xem), tự động xác nhận đơn (`auto_confirm`, mặc định **false**), ngưỡng cảnh báo bếp.

## Đa chi nhánh / cửa hàng
Một thương hiệu nhiều chi nhánh; menu soạn 1 lần ở cấp thương hiệu, mỗi chi nhánh chỉnh phần khác biệt.

- **Menu chung**: danh mục, món, tùy chọn, ảnh, mô tả, giá chuẩn do Owner quản lý; sửa 1 lần áp dụng mọi chi nhánh đang bán món đó.
- **Ghi đè theo chi nhánh** (`branch_item_overrides`): bật/tắt bán món, giá riêng, trạng thái Tạm hết riêng (cột `sold_out`, độc lập với `enabled`; Owner/Manager/Staff/Kitchen của chi nhánh đều đặt được — E-05), khung giờ bán riêng; (`branch_option_overrides`): hết tùy chọn riêng (vd. chi nhánh A hết trân châu).
- **Món riêng chi nhánh**: xem page riêng [[mon-rieng-va-duyet]].
- **Giá hiệu lực** = `COALESCE(branch_item_overrides.price, menu_items.price)`. Đổi giá chung **không ghi đè** chi nhánh đã có giá riêng (BR-13); trang quản trị hiện rõ chi nhánh dùng giá riêng, cho "Trở về giá chung".
- **Sửa giá riêng chi nhánh là ghi nguyên tử** (E-13, sau khi phát hiện lỗi 500 khi 2 request sửa giá cùng món/chi nhánh cùng lúc): `branch_item_prices::update` dùng 1 câu `INSERT ... ON DUPLICATE KEY UPDATE` thay vì `SELECT COUNT` rồi rẽ nhánh INSERT/UPDATE (khoảng hở đọc-rồi-ghi cũ). Các API ghi đè theo chi nhánh khác cùng pattern cũ (`branch_item_overrides.rs`, `branch_item_sold_out.rs`) **chưa sửa**, có thể gặp race tương tự — áp dụng cùng cách khi phát hiện lỗi 500 tương tự. Chi tiết kỹ thuật (bug query builder, test đồng thời): [[kien-truc-cong-nghe]].
- **Món mới trong menu chung**: Owner chọn áp dụng tất cả hay một số chi nhánh; mặc định tất cả. C-16: `POST /menu/items` nhận `branch_ids` tùy chọn — vắng/`null` = tất cả; mảng id = chỉ các chi nhánh đó bán, các chi nhánh khác được chèn `branch_item_overrides.enabled = false` (dùng lại cơ chế E-01, không thêm bảng); `[]`/id sai → 422 `branch_ids`. Chỉ hỏi phạm vi khi tạo mới (đổi sau qua màn Menu tại chi nhánh E-02); nhân bản (C-15) vẫn mặc định tất cả. FE: radio "Tất cả chi nhánh" / "Chỉ một số chi nhánh" + checkbox trong hộp thoại thêm món.
- **Đổi giá hàng loạt** chọn phạm vi: giá chung, hoặc giá riêng một/nhiều chi nhánh.
- **Sao chép chi nhánh**: tạo chi nhánh mới từ chi nhánh có sẵn (ghi đè menu, khu vực, cấu hình) — thuộc **Giai đoạn 2**, chưa chia nhỏ (xem [[lo-trinh-trien-khai]] mục 8).
- **Tạm đóng chi nhánh**: mọi QR hiện thông báo tạm nghỉ, dữ liệu giữ nguyên; không cho tạm đóng tới khi mọi phiên đã đóng (BR-16).
- **Khung giờ bán riêng chi nhánh (E-09)**: cột `time_from`/`time_to` nullable trên `branch_item_overrides` (migration `2026_12_19_000002`); API `GET/PUT/DELETE /branches/{branch}/item-hours[/{item}]` (nhóm MANAGEMENT + `require_branch`, audit `branch_item.hours`); PUT bắt buộc đủ hai đầu giờ (HH:MM, khác nhau, bắt đầu > kết thúc là qua nửa đêm), DELETE đặt cả hai NULL = dùng khung giờ món chung. `effective_menu` dùng `COALESCE(o.time_from, m.time_from)` / `COALESCE(o.time_to, m.time_to)` nên menu khách và kiểm tra giỏ (BR-08) tự áp khung giờ riêng. Chỉ áp cho món chung, không gồm danh mục hay món riêng chi nhánh. FE: màn Menu tại chi nhánh (`BranchMenuView.vue`, `lib/branchMenu.ts`) hiện khung giờ hiệu lực, nhãn "Khung giờ riêng", form đặt/bỏ.

## Liên quan
[[mo-hinh-du-lieu]] (bảng `categories`, `menu_items`, `option_groups`, `options`, `branch_item_overrides`, `branch_option_overrides`, `price_history`) · [[mon-rieng-va-duyet]] · [[quy-tac-nghiep-vu]] (BR-13, BR-14, BR-16) · [[vai-tro-va-quyen]] (Owner vs Manager) · [[lo-trinh-trien-khai]] (Làn C, E)
