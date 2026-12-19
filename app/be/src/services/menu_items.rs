//! Món ăn của menu chung (C-03): hằng giá trị, đếm/tìm/xóa mềm. API quản lý món ở C-04/C-05.
use laravel::db;

pub const STATIONS: [&str; 3] = ["kitchen", "bar", "counter"];
pub const STATUSES: [&str; 3] = ["on_sale", "sold_out", "hidden"];
pub const LABELS: [&str; 5] = ["new", "best", "spicy", "veg", "special"];

pub const NAME_MAX: usize = 80;
pub const DESCRIPTION_MAX: usize = 300;
pub const IMAGE_MAX: usize = 500;
/// Bước làm tròn giá (VNĐ); nghiệp vụ 4.2 cho phép cấu hình, tạm cố định một chỗ.
pub const PRICE_STEP: i64 = 1000;

/// Món lưu trong bảng `menu_items` (tiền là số nguyên VNĐ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub price: i64,
    pub compare_price: Option<i64>,
    pub station: String,
    pub status: String,
}

/// Số món chưa xóa (mọi trạng thái) của một danh mục.
pub async fn count_in_category(category_id: i64) -> laravel::Result<i64> {
    Ok(
        db::query!("SELECT COUNT(*) FROM menu_items WHERE category_id = {category_id} AND deleted_at IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
    )
}

/// Tìm món chưa xóa theo mã.
pub async fn find(id: i64) -> laravel::Result<Option<MenuItem>> {
    let row = db::query!(
        "SELECT id, category_id, name, price, compare_price, station, status FROM menu_items \
         WHERE id = {id} AND deleted_at IS NULL"
    )
    .select_one()
    .await?;
    row.map(|row| {
        Ok(MenuItem {
            id: row.try_get("id")?,
            category_id: row.try_get("category_id")?,
            name: row.try_get("name")?,
            price: row.try_get("price")?,
            compare_price: row.try_get("compare_price")?,
            station: row.try_get("station")?,
            status: row.try_get("status")?,
        })
    })
    .transpose()
}

/// Có món chưa xóa nào khác (trừ `except_id`) trong danh mục trùng tên (không phân biệt hoa thường) không.
/// Xét món chung, thêm món riêng của `branch_id` nếu có (món riêng không chặn tên của menu chung).
pub async fn name_taken(
    category_id: i64,
    name: &str,
    except_id: Option<i64>,
    branch_id: Option<i64>,
) -> laravel::Result<bool> {
    let key = name.trim().to_lowercase();
    let except = except_id.unwrap_or(0);
    let count = db::query!(
        "SELECT COUNT(*) FROM menu_items WHERE category_id = {category_id} AND name_key = {key} \
         AND deleted_at IS NULL AND id <> {except} \
         AND (branch_id IS NULL OR branch_id = {branch_id})"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(count > 0)
}

/// Tên hợp lệ: 1–80 ký tự sau khi bỏ khoảng trắng đầu/cuối.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("Tên món là bắt buộc."),
        n if n > NAME_MAX => Err("Tên món tối đa 80 ký tự."),
        _ => Ok(name.to_owned()),
    }
}

/// Làm tròn nửa lên tới bội số của `PRICE_STEP`; giá âm bị từ chối.
pub fn round_price(value: i64) -> Result<i64, &'static str> {
    if value < 0 {
        return Err("Giá phải là số nguyên không âm.");
    }
    value
        .checked_add(PRICE_STEP / 2)
        .map(|v| v / PRICE_STEP * PRICE_STEP)
        .ok_or("Giá quá lớn.")
}

/// Giá gốc (đã làm tròn) phải lớn hơn giá bán.
pub fn check_compare(price: i64, compare: Option<i64>) -> Result<(), &'static str> {
    match compare {
        Some(c) if c <= price => Err("Giá gốc phải lớn hơn giá bán."),
        _ => Ok(()),
    }
}

/// Mô tả tối đa 300 ký tự; rỗng = không có.
pub fn clean_description(text: &str) -> Result<Option<String>, &'static str> {
    let text = text.trim();
    if text.chars().count() > DESCRIPTION_MAX {
        return Err("Mô tả tối đa 300 ký tự.");
    }
    Ok((!text.is_empty()).then(|| text.to_owned()))
}

/// Đường dẫn ảnh món (C-08): rỗng = không có ảnh; còn lại phải là URL http/https ≤ 500 ký tự.
pub fn clean_image(url: &str) -> Result<Option<String>, &'static str> {
    let url = url.trim();
    if url.is_empty() {
        return Ok(None);
    }
    if url.chars().count() > IMAGE_MAX {
        return Err("Đường dẫn ảnh tối đa 500 ký tự.");
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Đường dẫn ảnh phải là URL http:// hoặc https://.");
    }
    Ok(Some(url.to_owned()))
}

/// Nhãn thuộc danh sách cho phép, không lặp.
pub fn clean_labels(labels: &[String]) -> Result<Vec<String>, &'static str> {
    let mut out: Vec<String> = Vec::new();
    for label in labels {
        if !LABELS.contains(&label.as_str()) {
            return Err("Nhãn không hợp lệ.");
        }
        if out.contains(label) {
            return Err("Nhãn bị lặp.");
        }
        out.push(label.clone());
    }
    Ok(out)
}

/// Thứ tự cuối danh mục cho món mới.
pub async fn next_sort(category_id: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "SELECT COALESCE(MAX(sort), 0) + 1 FROM menu_items WHERE category_id = {category_id} AND deleted_at IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(1))
}

/// Xóa mềm: giữ dữ liệu cho lịch sử đơn (BR-10). Trả true nếu có món bị xóa.
pub async fn soft_delete(id: i64) -> laravel::Result<bool> {
    let affected =
        db::query!("UPDATE menu_items SET deleted_at = CURRENT_TIMESTAMP WHERE id = {id} AND deleted_at IS NULL")
            .update()
            .await?;
    Ok(affected > 0)
}

/// Q-01: ghi lịch sử đổi giá (`branch_id` = None là giá chung) nếu giá thực sự thay đổi.
/// Không ghi khi `before` là None (món/giá riêng vừa được tạo, chưa có giá cũ để so sánh) hoặc giá không đổi.
pub async fn record_price_change(
    item_id: i64,
    branch_id: Option<i64>,
    before: Option<i64>,
    after: i64,
    changed_by: i64,
) -> laravel::Result<()> {
    if before == Some(after) || before.is_none() {
        return Ok(());
    }
    db::query!(
        "INSERT INTO price_history (item_id, branch_id, old_price, new_price, changed_by, changed_at) \
         VALUES ({item_id}, {branch_id}, {before}, {after}, {changed_by}, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}

/// Tên bản sao (C-15): hậu tố cố định, vẫn kiểm theo quy tắc tên món.
pub fn duplicate_name(name: &str) -> Result<String, &'static str> {
    clean_name(&format!("{name} (bản sao)"))
}

/// Chi nhánh hiện có không được chọn khi tạo món (C-16): các chi nhánh này bị tắt bán món mới.
pub fn excluded_branches(all: &[i64], selected: &[i64]) -> Vec<i64> {
    all.iter().copied().filter(|id| !selected.contains(id)).collect()
}

/// Thứ tự mới phải gồm đúng các mã hiện có, mỗi mã một lần (dùng cho sắp xếp danh mục và món).
pub fn check_order(ids: &[i64], existing: &[i64]) -> Result<(), &'static str> {
    let mut sent = ids.to_vec();
    sent.sort_unstable();
    if sent.windows(2).any(|w| w[0] == w[1]) {
        return Err("Danh sách bị lặp.");
    }
    let mut have = existing.to_vec();
    have.sort_unstable();
    if sent != have {
        return Err("Danh sách phải gồm đúng tất cả mục hiện có.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_1_den_80_ky_tu() {
        assert_eq!(clean_name("  Phở bò ").unwrap(), "Phở bò");
        assert!(clean_name("  ").is_err());
        assert!(clean_name(&"ố".repeat(81)).is_err());
        assert!(clean_name(&"ố".repeat(80)).is_ok());
    }

    #[test]
    fn lam_tron_gia() {
        assert_eq!(round_price(0), Ok(0));
        assert_eq!(round_price(55_400), Ok(55_000));
        assert_eq!(round_price(55_500), Ok(56_000));
        assert_eq!(round_price(400), Ok(0));
        assert!(round_price(-1).is_err());
        assert!(round_price(i64::MAX).is_err());
    }

    #[test]
    fn gia_goc_phai_lon_hon() {
        assert!(check_compare(55_000, None).is_ok());
        assert!(check_compare(55_000, Some(70_000)).is_ok());
        assert!(check_compare(55_000, Some(55_000)).is_err());
        assert!(check_compare(0, Some(0)).is_err());
    }

    #[test]
    fn mo_ta_toi_da_300() {
        assert_eq!(clean_description("  ").unwrap(), None);
        assert!(clean_description(&"a".repeat(300)).unwrap().is_some());
        assert!(clean_description(&"a".repeat(301)).is_err());
    }

    #[test]
    fn duong_dan_anh_hop_le() {
        assert_eq!(clean_image("  ").unwrap(), None);
        assert_eq!(
            clean_image(" https://cdn.sora.test/uploads/item/a.webp ").unwrap(),
            Some("https://cdn.sora.test/uploads/item/a.webp".into())
        );
        assert!(clean_image("http://localhost:3900/b.webp").is_ok());
        assert!(clean_image("javascript:alert(1)").is_err());
        assert!(clean_image("/uploads/item/a.webp").is_err());
        assert!(clean_image(&format!("https://x.test/{}", "a".repeat(490))).is_err());
    }

    #[test]
    fn nhan_hop_le_khong_lap() {
        assert!(clean_labels(&["spicy".into(), "veg".into()]).is_ok());
        assert!(clean_labels(&["spicy".into(), "spicy".into()]).is_err());
        assert!(clean_labels(&["hot".into()]).is_err());
    }

    #[test]
    fn loai_chi_nhanh_khong_duoc_chon() {
        assert_eq!(excluded_branches(&[1, 2, 3], &[2]), vec![1, 3]);
        assert_eq!(excluded_branches(&[1, 2], &[1, 2]), Vec::<i64>::new());
        assert_eq!(excluded_branches(&[], &[9]), Vec::<i64>::new());
    }
}
