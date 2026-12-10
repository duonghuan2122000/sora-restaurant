# Spec: R-08 — Xuất CSV

**Mã PBI**: R-08
**Hạng mục lộ trình**: R-08
Phạm vi BE, 3 giờ, phụ thuộc R-01, N-02. Tiêu chí xong: bucket riêng tư, tải bằng URL tạm.

- `GET /branches/{branch}/reports/revenue/export?from&to&group` (cùng bộ lọc, quyền Owner/Manager + `require_branch` như R-01).
- Ghi CSV (`ngay,so_phien,so_mon,doanh_thu,trung_binh_phien` + dòng `tong`) vào đĩa `private` (bucket `AWS_PRIVATE_BUCKET`), key `exports/revenue/<branch>/<uuid>.csv`.
- Trả `{url, filename, expires_in: 300}`; `url` là URL tạm 5 phút, không bao giờ URL công khai.
