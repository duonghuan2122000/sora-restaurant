# Spec: E-02 Màn "Menu tại chi nhánh"

**Mã PBI**: E-02
**Hạng mục lộ trình**: E-02 (FE, 3h, phụ thuộc E-01 hđ, C-06)

- FR-001: `/admin/menu/branch` (Owner + Manager) liệt kê món menu chung, có lọc danh mục.
- FR-002: mỗi món có công tắc bật/tắt bán tại chi nhánh hiện tại (`auth.currentBranch`); món chưa có ghi đè = đang bán.
- FR-003: bật/tắt gọi `PUT /branches/{b}/item-overrides/{item}` `{enabled}`; lỗi thì giữ trạng thái cũ và báo lỗi.
- FR-004: chưa chọn chi nhánh thì báo chọn, không gọi API.
