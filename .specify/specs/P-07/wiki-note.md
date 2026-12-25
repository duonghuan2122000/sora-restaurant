# Wiki-note: P-07 — Sửa món riêng đã duyệt → lưu đề xuất

- Đã làm: món riêng chi nhánh đang Đã duyệt khi bị sửa tên/giá/ảnh/mô tả/nhãn/trạm/khung giờ sẽ lưu thành một đề xuất chờ Owner duyệt lại thay vì ghi đè ngay bản khách đang thấy. Owner duyệt mới áp giá trị mới, món giữ nguyên `approval_status = 'approved'` suốt quá trình (khách không mất món khỏi menu lúc nào). Báo hết/mở bán lại tách thành endpoint riêng, luôn áp dụng ngay không cần duyệt.
- File code chính: `app/be/src/http/handlers/own_items.rs` (`OwnItem.edit_pending`, `update()`, `decide()`, `update_status()` mới), `app/be/src/routes/web.rs` (route `PATCH /branches/{branch}/own-items/{id}/status`).
- Quyết định/quy tắc mới:
  - Không thêm cột/bảng mới: tái dùng `item_approvals` — dòng mới nhất có `decision IS NULL` trong khi `menu_items.approval_status = 'approved'` nghĩa là đang có đề xuất sửa chờ duyệt (`edit_pending`).
  - `reject_reason` trong API own-items giờ lấy theo `decision` của dòng `item_approvals` mới nhất (không chỉ theo `approval_status`), để hiện được lý do từ chối cả khi món vẫn đang Đã duyệt (bị từ chối đề xuất sửa, không phải bị từ chối món).
  - Đang có một đề xuất chờ duyệt thì chặn gửi thêm đề xuất mới (409 `edit_pending`).
- Trang wiki nên cập nhật: trang mô tả nghiệp vụ "món riêng chi nhánh" / P-02-P-04 trong `wiki/nghiep-vu/` (nếu có) — bổ sung đoạn cơ chế đề xuất sửa P-07 như trên; trang `cong-nghe/` mô tả bảng `item_approvals` nên ghi rõ bảng này phục vụ cả luồng gửi duyệt lần đầu và luồng đề xuất sửa món đã duyệt.
