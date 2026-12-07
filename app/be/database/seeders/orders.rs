//! Seeder đơn mẫu (R-00): nhiều ngày, nhiều chi nhánh, đã đóng bàn — dữ liệu nền cho các báo cáo
//! (R-01 doanh thu, R-04 top món, R-06 hủy món, R-07 thời gian phục vụ). Chạy lại được, không tạo trùng
//! (gate theo `idempotency_key` tiền tố `seed-r00-`). "Doanh thu" = giá trị món đã phục vụ của bàn đã đóng.
use laravel::db::{self, seeder};
use laravel::time::{Dates, ToSpan};

use crate::services::{table_sessions, tables};

const DAYS: i64 = 10;
const SESSIONS_PER_DAY: i64 = 3;
const IDEMPOTENCY_PREFIX: &str = "seed-r00-";
const CATEGORY_KEY: &str = "mon-mau-r00";
const AREA_KEY: &str = "khu-mau-r00";
const TABLE_KEY: &str = "ban-mau-r00";
const SAMPLE_ITEMS: [(&str, i64); 3] = [
    ("Phở bò mẫu R-00", 55_000),
    ("Cơm gà mẫu R-00", 45_000),
    ("Trà đá mẫu R-00", 10_000),
];

#[seeder]
pub async fn orders() -> laravel::Result<()> {
    super::users().await?;

    let category_id = ensure_category().await?;
    let items = ensure_items(category_id).await?;

    let branches = db::query!("SELECT id, code FROM branches ORDER BY id").select().await?;
    for branch in branches {
        let branch_id: i64 = branch.try_get("id")?;
        let code: String = branch.try_get("code")?;
        let table_id = ensure_table(branch_id).await?;

        for day in 0..DAYS {
            // Một ngày không có đơn ở chi nhánh thứ hai, để báo cáo theo ngày xử lý được ngày trống.
            if day == 1 && code == "sora-q3" {
                continue;
            }

            for session_idx in 0..SESSIONS_PER_DAY {
                seed_session(branch_id, table_id, &code, day, session_idx, &items).await?;
            }
        }
    }

    Ok(())
}

async fn ensure_category() -> laravel::Result<i64> {
    if let Some(row) = db::query!("SELECT id FROM categories WHERE name_key = {CATEGORY_KEY}")
        .select_one()
        .await?
    {
        return row.try_get("id");
    }

    db::query!(
        "INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) \
         VALUES ('Món mẫu R-00', {CATEGORY_KEY}, 0, true, NOW(), NOW())"
    )
    .insert()
    .await?;

    db::query!("SELECT id FROM categories WHERE name_key = {CATEGORY_KEY}")
        .select_one()
        .await?
        .expect("vừa tạo danh mục mẫu")
        .try_get("id")
}

async fn ensure_items(category_id: i64) -> laravel::Result<Vec<(i64, String, i64)>> {
    let mut items = Vec::new();

    for (name, price) in SAMPLE_ITEMS {
        let key = name.to_lowercase();
        let existing = db::query!("SELECT id FROM menu_items WHERE category_id = {category_id} AND name_key = {key}")
            .select_one()
            .await?;

        let id: i64 = match existing {
            Some(row) => row.try_get("id")?,
            None => {
                db::query!(
                    "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
                     VALUES ({category_id}, {name}, {key}, {price}, 'kitchen', 'on_sale', 0, NOW(), NOW())"
                )
                .insert()
                .await?;

                db::query!("SELECT id FROM menu_items WHERE category_id = {category_id} AND name_key = {key}")
                    .select_one()
                    .await?
                    .expect("vừa tạo món mẫu")
                    .try_get("id")?
            }
        };

        items.push((id, name.to_string(), price));
    }

    Ok(items)
}

async fn ensure_table(branch_id: i64) -> laravel::Result<i64> {
    let area_id: i64 = match db::query!("SELECT id FROM areas WHERE branch_id = {branch_id} AND name_key = {AREA_KEY}")
        .select_one()
        .await?
    {
        Some(row) => row.try_get("id")?,
        None => {
            db::query!(
                "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
                 VALUES ({branch_id}, 'Khu mẫu R-00', {AREA_KEY}, 0, NOW(), NOW())"
            )
            .insert()
            .await?;

            db::query!("SELECT id FROM areas WHERE branch_id = {branch_id} AND name_key = {AREA_KEY}")
                .select_one()
                .await?
                .expect("vừa tạo khu vực mẫu")
                .try_get("id")?
        }
    };

    if let Some(row) = db::query!("SELECT id FROM tables WHERE branch_id = {branch_id} AND name_key = {TABLE_KEY}")
        .select_one()
        .await?
    {
        return row.try_get("id");
    }

    let token = tables::new_token();
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, created_at, updated_at) \
         VALUES ({branch_id}, {area_id}, 'Bàn mẫu R-00', {TABLE_KEY}, 4, {token}, NOW(), NOW())"
    )
    .insert()
    .await?;

    db::query!("SELECT id FROM tables WHERE branch_id = {branch_id} AND name_key = {TABLE_KEY}")
        .select_one()
        .await?
        .expect("vừa tạo bàn mẫu")
        .try_get("id")
}

/// Một phiên bàn đã đóng, kèm một lượt gọi với vài món (đa số phục vụ, một số hủy).
async fn seed_session(
    branch_id: i64,
    table_id: i64,
    code: &str,
    day: i64,
    session_idx: i64,
    items: &[(i64, String, i64)],
) -> laravel::Result<()> {
    let idempotency_key = format!("{IDEMPOTENCY_PREFIX}{code}-{day}-{session_idx}");
    if db::query!("SELECT id FROM order_batches WHERE idempotency_key = {idempotency_key}")
        .select_one()
        .await?
        .is_some()
    {
        return Ok(());
    }

    let opened_at = laravel::now()
        .minus((day as i32).days())
        .minus((session_idx as i32 * 2).hours());
    let closed_at = opened_at.plus(40.minutes());
    let confirmed_at = opened_at.plus(2.minutes());
    let cooking_at = confirmed_at.plus(3.minutes());
    let ready_at = cooking_at.plus(8.minutes());
    let served_at = ready_at.plus(4.minutes());
    let (opened_ts, closed_ts) = (opened_at.timestamp(), closed_at.timestamp());
    let (confirmed_ts, cooking_ts, ready_ts, served_ts) = (
        confirmed_at.timestamp(),
        cooking_at.timestamp(),
        ready_at.timestamp(),
        served_at.timestamp(),
    );

    let token = table_sessions::new_token();
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, closed_at, items_total, created_at, updated_at) \
         VALUES ({branch_id}, {table_id}, {token}, 'closed', {opened_ts}, {closed_ts}, 0, {opened_ts}, {closed_ts})"
    )
    .insert()
    .await?;

    let session_id: i64 = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .select_one()
        .await?
        .expect("vừa tạo phiên bàn mẫu")
        .try_get("id")?;

    db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, source, status, confirmed_at, created_at, updated_at) \
         VALUES ({session_id}, {idempotency_key}, 'guest', 'confirmed', {confirmed_ts}, {opened_ts}, {confirmed_ts})"
    )
    .insert()
    .await?;

    let batch_id: i64 = db::query!("SELECT id FROM order_batches WHERE idempotency_key = {idempotency_key}")
        .select_one()
        .await?
        .expect("vừa tạo lượt gọi mẫu")
        .try_get("id")?;

    // Phiên đầu của ngày 0 bị hủy toàn bộ: doanh thu phiên = 0, phục vụ test trường hợp biên.
    let all_cancelled = day == 0 && session_idx == 0;
    let item_count = 2 + (session_idx % 3);
    let mut revenue: i64 = 0;

    for n in 0..item_count {
        let (item_id, name, price) = &items[((day + session_idx + n) as usize) % items.len()];
        let qty = 1 + (n % 2);
        let line_total = price * qty;
        let cancelled = all_cancelled || (session_idx == 2 && day % 4 == 0 && n == item_count - 1);

        if cancelled {
            db::query!(
                "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
                 status, cancel_reason, confirmed_at, cooking_at, cancelled_at, created_at, updated_at) \
                 VALUES ({batch_id}, {item_id}, {name}, {price}, {qty}, {line_total}, 'cancelled', \
                 'Hết nguyên liệu (dữ liệu mẫu)', {confirmed_ts}, {cooking_ts}, {served_ts}, {opened_ts}, {served_ts})"
            )
            .insert()
            .await?;
        } else {
            revenue += line_total;
            db::query!(
                "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
                 status, confirmed_at, cooking_at, ready_at, served_at, created_at, updated_at) \
                 VALUES ({batch_id}, {item_id}, {name}, {price}, {qty}, {line_total}, 'served', \
                 {confirmed_ts}, {cooking_ts}, {ready_ts}, {served_ts}, {opened_ts}, {served_ts})"
            )
            .insert()
            .await?;
        }
    }

    db::query!("UPDATE table_sessions SET items_total = {revenue} WHERE id = {session_id}")
        .update()
        .await?;

    Ok(())
}
