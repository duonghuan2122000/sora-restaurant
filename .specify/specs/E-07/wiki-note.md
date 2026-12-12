# Wiki note: E-07
- Đã làm: bảng `branch_option_overrides` + API GET/PUT hết tùy chọn theo chi nhánh.
- Code chính: migration 2026_12_11_000001, handlers/branch_option_sold_out.rs, routes/web.rs, tests/branch_option_sold_out.rs.
- Quy tắc: `options.sold_out` (toàn cục, C-09) khác `branch_option_overrides.sold_out` (theo chi nhánh); mọi vai trò vận hành được gọi, như E-05.
- Chưa làm: áp vào menu khách/giá đơn (cần hạng mục sau).
- Wiki nên cập nhật: trang API/ghi đè chi nhánh; lộ trình tick E-07.
