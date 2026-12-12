# Đặc tả: E-07

**Mã PBI**: E-07
**Hạng mục lộ trình**: E-07

Migration `branch_option_overrides` (branch_id, option_id, sold_out) và API hết tùy chọn theo chi nhánh (nghiệp vụ: "hết tùy chọn riêng", vd. chi nhánh A hết trân châu).
- GET `/branches/{branch}/option-sold-out`: danh sách tùy chọn đang hết tại chi nhánh.
- PUT `/branches/{branch}/option-sold-out/{option}` body `{sold_out: bool}`: upsert; 422 sai kiểu, 404 tùy chọn không tồn tại/đã xóa mềm, 403 sai chi nhánh.
- Quyền: owner, manager, staff, kitchen (như E-05). Ghi audit `branch_option.sold_out`.
- Ngoài phạm vi: áp trạng thái vào menu khách / kiểm tra khi gửi đơn (hạng mục khác).
