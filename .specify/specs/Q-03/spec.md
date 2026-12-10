# Đặc tả tính năng: API đổi giá chung kèm chi nhánh giữ giá riêng

**Mã PBI**: Q-03
**Hạng mục lộ trình**: Q-03
**Ngày tạo**: 2026-12-10
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả
BR-13: khi Owner đổi giá chung của món mà một số chi nhánh đã có giá riêng, giá riêng được giữ. API phải trả danh sách các chi nhánh không bị ảnh hưởng (để màn xác nhận Q-04 hiển thị) và cho Owner chọn áp giá mới đè lên cả giá riêng.

## Kịch bản chấp nhận
1. `GET /menu/items/{id}/price-overrides` trả các chi nhánh đang giữ giá riêng của món (id, tên, giá riêng). Chỉ Owner.
2. `PUT /menu/items/{id}/base-price` `{price}` (mặc định `override_branches=false`): đổi giá chung, giữ giá riêng; trả `{item, kept_branches, overridden_branches: []}`.
3. Với `override_branches=true`: giá riêng của các chi nhánh bị gỡ (về giá chung mới); trả `kept_branches: []`, `overridden_branches` là các chi nhánh vừa bị đè.
4. Mọi thay đổi giá ghi `price_history` (Q-01): giá chung, và từng chi nhánh bị đè (giá riêng cũ → giá chung mới).
5. Giá làm tròn theo quy tắc hiện có; giá âm/thiếu → 422; món không tồn tại hoặc không phải món chung → 404.

## Yêu cầu
- FR-001..FR-005 tương ứng 5 kịch bản trên. Không đổi API `PUT /menu/items/{id}` hiện có.
- Ngoài phạm vi: màn hình FE (Q-04), sửa hàng loạt (Q-05).
