# Sora Restaurant — Wiki (LLM-wiki)

Wiki tri thức cho dự án Sora Restaurant (app menu QR cho chuỗi quán, xem `/home/user/sora-restaurant/CLAUDE.md` ở gốc repo cho quy ước code). Đây là **tầng wiki** do LLM biên soạn/duy trì, khác RAG: đọc 1 lần, tích hợp, giữ mới dần.

## Vị trí & cấu trúc

Wiki tổ chức theo **cây thư mục theo domain** (không phẳng):

```
wiki/
  CLAUDE.md              ← file này (schema)
  index.md               ← catalog mọi page, có path đầy đủ
  log.md                 ← nhật ký ingest/query/lint theo thời gian
  raw/                   ← (hiện trống) nguồn thô rời khi ingest (ảnh, ghi chú họp, export ngoài...)
  nghiep-vu/             ← page nghiệp vụ: vai trò, luồng khách, menu, đa chi nhánh, đơn/KDS, BR, mô hình dữ liệu, báo cáo
  cong-nghe/             ← page kiến trúc & công nghệ: stack, realtime, lưu trữ file
  lo-trinh/              ← page lộ trình & trạng thái triển khai thực tế
  prototype/             ← page đối chiếu UI/UX mẫu
```

Raw sources của dự án này phần lớn **không nằm trong `wiki/raw/`** mà nằm thẳng trong repo (`docs/`, `prototype/`, `app/` ở project root) — đó vẫn là raw, bất biến, LLM chỉ đọc. `wiki/raw/` chỉ dùng khi ingest thêm tài liệu rời.

Thêm page mới: đặt vào đúng thư mục domain có sẵn; chỉ tạo thư mục domain mới khi một nhóm chủ đề không khớp 4 thư mục trên (ví dụ sau này có nhiều page vận hành/triển khai thực tế — devops, bảo mật...).

## Domain & loại page

- **`nghiep-vu/`**
  - `vai-tro-va-quyen.md` — 5 vai trò, phạm vi, được/không được làm.
  - Mỗi luồng lớn 1 page: `luong-khach-goi-mon.md`, `menu-va-da-chi-nhanh.md`, `mon-rieng-va-duyet.md`, `ban-va-qr.md`, `xu-ly-don-va-kds.md`, `bao-cao.md`.
  - `mo-hinh-du-lieu.md` — toàn bộ bảng, tách mục trong cùng page (không tách file nhỏ lẻ vì các bảng liên kết chặt).
  - `quy-tac-nghiep-vu.md` — BR-01…BR-17, mỗi quy tắc 1 mục, liên kết tới page nghiệp vụ liên quan.
- **`cong-nghe/`**
  - `kien-truc-cong-nghe.md` (tổng quan stack), `thoi-gian-thuc.md` (Reverb/Broadcasting/kênh), `luu-tru-file.md` (Garage/S3), `dang-nhap-va-phien.md` (A-01), `kiem-vai-tro.md` (A-04), `kiem-chi-nhanh.md` (A-05), `api-nhan-vien.md` (A-07).
- **`lo-trinh/`**
  - `lo-trinh-trien-khai.md` (tổng quan đợt/làn + cách đọc lo-trinh.md), `trang-thai-code.md` (ghi nhận trạng thái thực tế `app/be`/`app/fe` — cập nhật mỗi lần ingest code mới, vì đây đổi nhanh nhất).
- **`prototype/`**
  - `prototype-ui.md` — đối chiếu UI/UX mẫu với nghiệp vụ, ghi mismatch nếu có.

## Quy ước riêng domain này

- Viết bằng **tiếng Việt** (khớp quy ước dự án).
- Mỗi page có frontmatter YAML: `title`, `date` (ngày cập nhật page, không phải ngày tạo), `tags`, `sources` (đường dẫn file nguồn trong repo, relative từ root).
- Liên kết chéo dùng Obsidian-style `[[Tên Page]]` (không kèm path/thư mục) — tên page = tên file không đuôi `.md`, phải **duy nhất trong toàn wiki** dù ở thư mục nào, để link không cần path.
- Khi tài liệu nguồn (`docs/*.md`) đổi, so sánh với page wiki tương ứng; nếu mâu thuẫn, **sửa page để khớp nguồn mới nhất** và ghi chú ngắn "cập nhật theo docs/... ngày ..." trong page, không giữ bản cũ.
- Mã BR-xx, mã hạng mục lộ trình (N-xx, A-xx, …) viết nguyên dạng để dễ grep.
- Không cần Dataview phức tạp — frontmatter chỉ để lọc nhanh bằng mắt/`grep`.
- Khi codebase (`app/be`, `app/fe`) có tiến triển thật (migration mới, endpoint mới, module mới), cập nhật `trang-thai-code.md` và đối chiếu với `lo-trinh-trien-khai.md` (đánh dấu hạng mục nào đã khớp thực tế — nhưng **không tự đánh dấu 🚧/✅ trong `docs/lo-trinh.md` gốc**, đó là việc của skill `sora-new-feature`, wiki chỉ quan sát và ghi nhận).

## Workflow

- **Ingest**: đọc nguồn → tóm tắt vào page phù hợp (tạo mới hoặc update) → cập nhật `index.md` → rà các page khác có bị ảnh hưởng (đặc biệt `quy-tac-nghiep-vu.md` hay bị nhiều luồng trỏ tới) → ghi `log.md`.
- **Query**: đọc `index.md` → vào đúng page → tổng hợp có trỏ nguồn (`[[page]]` hoặc đường dẫn file gốc trong repo).
- **Lint**: kiểm tra page vs nguồn (`docs/*.md` là nguồn thẩm quyền cao nhất cho nghiệp vụ/công nghệ), orphan page, mã BR/hạng mục nhắc tới nhưng chưa có mục riêng.
