# Wiki note: E-14
- destroy (trở về giá chung) chỉ ghi audit_logs + price_history khi UPDATE ... AND price IS NOT NULL ảnh hưởng >= 1 dòng; 2 request đồng thời chỉ sinh 1 audit.
- File: app/be/src/http/handlers/branch_item_prices.rs; test hai_request_tro_ve_gia_chung_dong_thoi_chi_ghi_mot_audit.
- Wiki nên cập nhật: trang giá riêng chi nhánh / nhật ký (E-03, E-13).
