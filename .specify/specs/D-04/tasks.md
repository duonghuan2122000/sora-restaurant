# Danh sách công việc: API tạo bàn hàng loạt (D-04)

Thứ tự tuần tự; `[P]` = có thể làm song song.

- [X] T001 Kiểm tra migration `app/be/database/migrations/2026_12_05_000020_create_tables_table.rs` xem có unique index `(branch_id, name_key)` không; ghi kết quả vào `.specify/specs/D-04/evidence/notes.txt`
- [X] T002 Thêm `BULK_MAX = 50` và hàm `check_bulk_names` trong `app/be/src/services/tables.rs`
- [X] T003 Viết test đơn vị cho `check_bulk_names` (trùng trong lô, trùng không phân biệt hoa thường, tên rỗng, tên > 30 ký tự, lô rỗng, vượt BULK_MAX) trong `app/be/src/services/tables.rs`
- [X] T004 Thêm handler `bulk_store` trong `app/be/src/http/handlers/tables.rs` (validate → transaction INSERT → audit `table.create` từng bàn → 201)
- [X] T005 Đăng ký route `POST /branches/{branch}/tables/bulk` trong `app/be/src/routes/web.rs`, nhóm Manager + require_branch, cạnh route bàn
- [ ] T006 [P] Test tích hợp hoặc kiểm thử thủ công cho: lô hợp lệ 201; trùng với DB → 422 nêu tên, 0 bàn được tạo; trùng trong lô → 422; khu vực khác chi nhánh → 422 — ghi vào `app/be/tests/` nếu có mẫu, nếu không ghi `.specify/specs/D-04/evidence/`
- [ ] T007 Chạy `cargo fmt --check`, `cargo clippy` và `cargo test` trong `app/be`; ghi tóm tắt vào `.specify/specs/D-04/evidence/test-summary.txt` (chỉ trích dòng kết quả)
- [ ] T008 Ghi bằng chứng: kết quả test và các request mẫu (curl hoặc test output) vào `.specify/specs/D-04/evidence/`
- [X] T009 Ghi `.specify/specs/D-04/wiki-note.md` (≤ 25 dòng) theo chế độ `--batch`
