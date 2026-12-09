# Spec: E-04 UI giá riêng chi nhánh

**Mã PBI**: E-04
**Hạng mục lộ trình**: E-04

FE, 3 giờ, phụ thuộc E-02, E-03 (hđ). Nghiệp vụ: BR-13; giá hiệu lực = giá chi nhánh nếu có, không thì giá chung.

- Trên `/admin/menu/branch` mỗi món hiện giá hiệu lực; món dùng giá riêng có nhãn "Giá riêng (giá chung X)".
- "Đặt giá riêng": số nguyên không âm, lưu qua `PUT /branches/{b}/item-prices/{i}`; sai định dạng báo lỗi tại ô.
- "Trở về giá chung" (chỉ món có giá riêng): `DELETE`, bỏ nhãn.
- Lỗi API giữ nguyên trạng thái cũ và hiện thông báo.
