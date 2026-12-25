//! Báo cáo (làn R). R-01: doanh thu theo ngày của một chi nhánh.
//! "Doanh thu" = tổng `line_total` món `served` của phiên bàn `closed` (docs/nghiep-vu.md mục 9).
//! Quyền (Owner/Manager, Manager chỉ chi nhánh được giao) kiểm bởi route (`require_roles` + `require_branch`).
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::services::opening_hours::{VN_OFFSET_SECS, civil_from_days, days_from_civil, parse_date};

/// Số ngày tối đa của một lần xem.
const MAX_DAYS: i64 = 92;
/// Mặc định: 7 ngày gần nhất tính cả hôm nay.
const DEFAULT_DAYS: i64 = 7;
/// Đĩa bucket riêng tư (`AWS_PRIVATE_BUCKET`, xem `config/filesystems.rs`).
const EXPORT_DISK: &str = "private";

#[laravel::query]
pub struct RevenueQuery {
    from: Option<String>,
    to: Option<String>,
    /// `day` (mặc định), `week` (thứ Hai đầu tuần) hoặc `month`; `date` của mỗi dòng là ngày đầu kỳ.
    group: Option<String>,
}

#[derive(Serialize, Default, Clone, Copy)]
pub struct Totals {
    sessions: i64,
    items: i64,
    revenue: i64,
    avg_per_session: i64,
}

#[derive(Serialize)]
pub struct Day {
    date: String,
    #[serde(flatten)]
    totals: Totals,
}

#[derive(Serialize)]
pub struct Revenue {
    branch_id: i64,
    from: String,
    to: String,
    group: String,
    days: Vec<Day>,
    totals: Totals,
}

fn fmt_day(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn totals(sessions: i64, items: i64, revenue: i64) -> Totals {
    Totals {
        sessions,
        items,
        revenue,
        avg_per_session: if sessions > 0 { revenue / sessions } else { 0 },
    }
}

/// Ngày đầu kỳ chứa ngày `n` (số ngày kể từ epoch).
fn bucket_start(n: i64, group: &str) -> i64 {
    match group {
        "week" => n - (n + 3).rem_euclid(7), // epoch là thứ Năm
        "month" => {
            let (y, m, _) = civil_from_days(n);
            days_from_civil(y, m, 1)
        }
        _ => n,
    }
}

/// Đọc `from`/`to` (YYYY-MM-DD, giờ VN): mặc định 7 ngày gần nhất, tối đa 92 ngày; sai thì 422.
fn date_range(from: &Option<String>, to: &Option<String>) -> laravel::Result<(i64, i64)> {
    let today = (laravel::now().timestamp().as_second() + VN_OFFSET_SECS).div_euclid(86_400);
    let mut errors = InvalidInput::new();
    let mut day = |key: &'static str, value: &Option<String>, default: i64| match value {
        None => default,
        Some(s) => parse_date(s).unwrap_or_else(|| {
            errors = std::mem::take(&mut errors).with(key, "Ngày phải có dạng YYYY-MM-DD.");
            default
        }),
    };
    let to = day("to", to, today);
    let from = day("from", from, to - (DEFAULT_DAYS - 1));
    if errors.is_empty() && from > to {
        errors = errors.with("from", "Ngày bắt đầu phải trước hoặc bằng ngày kết thúc.");
    } else if errors.is_empty() && to - from + 1 > MAX_DAYS {
        errors = errors.with("to", format!("Khoảng xem tối đa {MAX_DAYS} ngày."));
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }
    Ok((from, to))
}

/// GET /branches/{branch}/reports/revenue?from=YYYY-MM-DD&to=YYYY-MM-DD
pub async fn revenue(Params(branch_id): Params<i64>, Query(q): Query<RevenueQuery>) -> laravel::Result<Json<Revenue>> {
    Ok(Json(revenue_data(branch_id, &q).await?))
}

async fn revenue_data(branch_id: i64, q: &RevenueQuery) -> laravel::Result<Revenue> {
    let (from, to) = date_range(&q.from, &q.to)?;
    let group = q.group.as_deref().unwrap_or("day");
    if !["day", "week", "month"].contains(&group) {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("group", "Nhóm phải là day, week hoặc month."),
        ));
    }

    // Ngày VN [from, to] → Unix giây UTC.
    let start = from * 86_400 - VN_OFFSET_SECS;
    let end = (to + 1) * 86_400 - VN_OFFSET_SECS;
    let rows = db::query!(
        "SELECT DATE_FORMAT(DATE_ADD(ts.closed_at, INTERVAL 7 HOUR), '%Y-%m-%d') AS d, \
                CAST(COUNT(DISTINCT ts.id) AS SIGNED) AS sessions, \
                CAST(COALESCE(SUM(CASE WHEN oi.status = 'served' THEN oi.qty END), 0) AS SIGNED) AS items, \
                CAST(COALESCE(SUM(CASE WHEN oi.status = 'served' THEN oi.line_total END), 0) AS SIGNED) AS revenue \
         FROM table_sessions ts \
         LEFT JOIN order_batches ob ON ob.session_id = ts.id \
         LEFT JOIN order_items oi ON oi.batch_id = ob.id \
         WHERE ts.branch_id = {branch_id} AND ts.status = 'closed' \
           AND ts.closed_at >= FROM_UNIXTIME({start}) AND ts.closed_at < FROM_UNIXTIME({end}) \
         GROUP BY d"
    )
    .select()
    .await?;

    let mut by_date = std::collections::HashMap::new();
    for row in &rows {
        let d: String = row.try_get("d")?;
        by_date.insert(
            d,
            (
                row.try_get::<i64>("sessions")?,
                row.try_get::<i64>("items")?,
                row.try_get::<i64>("revenue")?,
            ),
        );
    }

    let (mut ts, mut ti, mut tr) = (0, 0, 0);
    // Gộp từng ngày vào kỳ; kỳ đầu/cuối chỉ tính phần nằm trong [from, to].
    let mut buckets: Vec<(i64, (i64, i64, i64))> = Vec::new();
    for n in from..=to {
        let (s, i, r) = by_date.get(&fmt_day(n)).copied().unwrap_or_default();
        (ts, ti, tr) = (ts + s, ti + i, tr + r);
        let start = bucket_start(n, group);
        match buckets.last_mut() {
            Some((b, acc)) if *b == start => *acc = (acc.0 + s, acc.1 + i, acc.2 + r),
            _ => buckets.push((start, (s, i, r))),
        }
    }
    let days = buckets
        .into_iter()
        .map(|(start, (s, i, r))| Day {
            date: fmt_day(start),
            totals: totals(s, i, r),
        })
        .collect();

    Ok(Revenue {
        branch_id,
        from: fmt_day(from),
        to: fmt_day(to),
        group: group.to_string(),
        days,
        totals: totals(ts, ti, tr),
    })
}

#[derive(Serialize)]
pub struct ChainBranch {
    branch_id: i64,
    code: String,
    name: String,
    #[serde(flatten)]
    totals: Totals,
}

#[derive(Serialize)]
pub struct ChainRevenue {
    from: String,
    to: String,
    branches: Vec<ChainBranch>,
    totals: Totals,
}

/// GET /reports/revenue/chain?from&to — Owner: doanh thu từng chi nhánh + tổng toàn chuỗi (R-09).
/// Cùng định nghĩa doanh thu và giới hạn khoảng ngày (422) với `revenue_data`, nhưng gộp doanh thu mọi
/// chi nhánh trong MỘT câu truy vấn (`GROUP BY branch_id`) thay vì lặp `revenue_data()` theo từng chi nhánh
/// — tránh N+1 khi số chi nhánh tăng (T-02).
pub async fn chain_revenue(Query(q): Query<RevenueQuery>) -> laravel::Result<Json<ChainRevenue>> {
    let (from, to) = date_range(&q.from, &q.to)?;
    let start = from * 86_400 - VN_OFFSET_SECS;
    let end = (to + 1) * 86_400 - VN_OFFSET_SECS;

    let rows = db::query!("SELECT id, code, name FROM branches ORDER BY id")
        .select()
        .await?;
    let agg = db::query!(
        "SELECT ts.branch_id AS branch_id, \
                CAST(COUNT(DISTINCT ts.id) AS SIGNED) AS sessions, \
                CAST(COALESCE(SUM(CASE WHEN oi.status = 'served' THEN oi.qty END), 0) AS SIGNED) AS items, \
                CAST(COALESCE(SUM(CASE WHEN oi.status = 'served' THEN oi.line_total END), 0) AS SIGNED) AS revenue \
         FROM table_sessions ts \
         LEFT JOIN order_batches ob ON ob.session_id = ts.id \
         LEFT JOIN order_items oi ON oi.batch_id = ob.id \
         WHERE ts.status = 'closed' \
           AND ts.closed_at >= FROM_UNIXTIME({start}) AND ts.closed_at < FROM_UNIXTIME({end}) \
         GROUP BY ts.branch_id"
    )
    .select()
    .await?;
    let mut by_branch = std::collections::HashMap::new();
    for row in &agg {
        by_branch.insert(
            row.try_get::<i64>("branch_id")?,
            (
                row.try_get::<i64>("sessions")?,
                row.try_get::<i64>("items")?,
                row.try_get::<i64>("revenue")?,
            ),
        );
    }

    let (mut branches, mut sum) = (Vec::new(), (0, 0, 0));
    for row in &rows {
        let branch_id: i64 = row.try_get("id")?;
        let (s, i, r) = by_branch.get(&branch_id).copied().unwrap_or_default();
        sum = (sum.0 + s, sum.1 + i, sum.2 + r);
        branches.push(ChainBranch {
            branch_id,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            totals: totals(s, i, r),
        });
    }
    Ok(Json(ChainRevenue {
        from: fmt_day(from),
        to: fmt_day(to),
        branches,
        totals: totals(sum.0, sum.1, sum.2),
    }))
}

#[derive(Serialize)]
pub struct Export {
    url: String,
    filename: String,
    expires_in: u64,
}

/// GET /branches/{branch}/reports/revenue/export?from&to&group — ghi CSV vào bucket riêng tư (đĩa `private`)
/// và trả URL tạm 5 phút (R-08). Cùng bộ lọc và quyền với `revenue`; không bao giờ trả URL công khai.
pub async fn export_revenue(
    Params(branch_id): Params<i64>,
    Query(q): Query<RevenueQuery>,
) -> laravel::Result<Json<Export>> {
    let r = revenue_data(branch_id, &q).await?;
    let mut csv = String::from("ngay,so_phien,so_mon,doanh_thu,trung_binh_phien\n");
    for d in &r.days {
        let t = d.totals;
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            d.date, t.sessions, t.items, t.revenue, t.avg_per_session
        ));
    }
    let t = r.totals;
    csv.push_str(&format!(
        "tong,{},{},{},{}\n",
        t.sessions, t.items, t.revenue, t.avg_per_session
    ));

    let path = format!("exports/revenue/{branch_id}/{}.csv", laravel::str::uuid());
    let disk = laravel::storage::disk(EXPORT_DISK)?;
    disk.put(&path, csv.into_bytes()).await?;
    let url = disk.temporary_url(&path, 5.minutes()).await?;
    Ok(Json(Export {
        url: url.to_string(),
        filename: format!("doanh-thu-{branch_id}-{}_{}.csv", r.from, r.to),
        expires_in: 300,
    }))
}

#[laravel::query]
pub struct TopItemsQuery {
    from: Option<String>,
    to: Option<String>,
    category_id: Option<i64>,
    /// Khung giờ gọi món (giờ VN): hour_from <= giờ < hour_to, mặc định cả ngày 0..24.
    hour_from: Option<i64>,
    hour_to: Option<i64>,
    /// `best` (mặc định) = bán chạy, `worst` = bán ế (kể cả món chưa bán được phần nào).
    sort: Option<String>,
    /// `qty` (mặc định) hoặc `revenue`.
    by: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize)]
pub struct TopItem {
    item_id: i64,
    name: String,
    category_id: i64,
    qty: i64,
    revenue: i64,
}

#[derive(Serialize)]
pub struct TopItems {
    branch_id: i64,
    from: String,
    to: String,
    items: Vec<TopItem>,
}

/// GET /branches/{branch}/reports/top-items?from&to&category_id&hour_from&hour_to&sort=best|worst&by=qty|revenue&limit
/// Chỉ tính món `served` của phiên `closed` (cùng định nghĩa doanh thu với `revenue`).
pub async fn top_items(
    Params(branch_id): Params<i64>,
    Query(q): Query<TopItemsQuery>,
) -> laravel::Result<Json<TopItems>> {
    let (from, to) = date_range(&q.from, &q.to)?;
    let (hf, ht) = (q.hour_from.unwrap_or(0), q.hour_to.unwrap_or(24));
    let limit = q.limit.unwrap_or(10);
    let mut errors = InvalidInput::new();
    if !(0..=23).contains(&hf) || !(1..=24).contains(&ht) || hf >= ht {
        errors = errors.with("hour_from", "Khung giờ phải thỏa 0 <= hour_from < hour_to <= 24.");
    }
    if !matches!(q.sort.as_deref(), None | Some("best" | "worst")) {
        errors = errors.with("sort", "sort phải là best hoặc worst.");
    }
    if !matches!(q.by.as_deref(), None | Some("qty" | "revenue")) {
        errors = errors.with("by", "by phải là qty hoặc revenue.");
    }
    if !(1..=50).contains(&limit) {
        errors = errors.with("limit", "limit từ 1 đến 50.");
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }
    let worst = q.sort.as_deref() == Some("worst");
    let by_revenue = q.by.as_deref() == Some("revenue");
    let cat = q.category_id.unwrap_or(0); // 0 = mọi danh mục
    let start = from * 86_400 - VN_OFFSET_SECS;
    let end = (to + 1) * 86_400 - VN_OFFSET_SECS;
    // LEFT JOIN: món chưa bán được phần nào vẫn có dòng (cần cho "bán ế").
    let rows = db::query!(
        "SELECT mi.id AS id, mi.name AS name, mi.category_id AS category_id, \
                CAST(COALESCE(SUM(sold.qty), 0) AS SIGNED) AS qty, \
                CAST(COALESCE(SUM(sold.line_total), 0) AS SIGNED) AS revenue \
         FROM menu_items mi \
         LEFT JOIN (SELECT oi.item_id, oi.qty, oi.line_total \
                    FROM order_items oi \
                    JOIN order_batches ob ON ob.id = oi.batch_id \
                    JOIN table_sessions ts ON ts.id = ob.session_id \
                    WHERE oi.status = 'served' AND ts.status = 'closed' AND ts.branch_id = {branch_id} \
                      AND ts.closed_at >= FROM_UNIXTIME({start}) AND ts.closed_at < FROM_UNIXTIME({end}) \
                      AND HOUR(DATE_ADD(oi.created_at, INTERVAL 7 HOUR)) >= {hf} \
                      AND HOUR(DATE_ADD(oi.created_at, INTERVAL 7 HOUR)) < {ht}) sold ON sold.item_id = mi.id \
         WHERE mi.deleted_at IS NULL AND (mi.branch_id IS NULL OR (mi.branch_id = {branch_id} AND mi.approval_status = 'approved')) \
           AND ({cat} = 0 OR mi.category_id = {cat}) \
         GROUP BY mi.id, mi.name, mi.category_id"
    )
    .select()
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(TopItem {
            item_id: row.try_get("id")?,
            name: row.try_get("name")?,
            category_id: row.try_get("category_id")?,
            qty: row.try_get("qty")?,
            revenue: row.try_get("revenue")?,
        });
    }
    let key = |i: &TopItem| {
        if by_revenue {
            (i.revenue, i.qty)
        } else {
            (i.qty, i.revenue)
        }
    };
    items.sort_by(|a, b| {
        let o = key(a).cmp(&key(b));
        (if worst { o } else { o.reverse() }).then(a.item_id.cmp(&b.item_id))
    });
    items.truncate(limit as usize);

    Ok(Json(TopItems {
        branch_id,
        from: fmt_day(from),
        to: fmt_day(to),
        items,
    }))
}

/// Số dòng mỗi trang của báo cáo hủy món.
const CANCEL_PAGE: i64 = 50;

#[laravel::query]
pub struct CancellationQuery {
    from: Option<String>,
    to: Option<String>,
    page: Option<i64>,
}

#[derive(Serialize)]
pub struct Cancellation {
    id: i64,
    item_name: String,
    table_name: String,
    qty: i64,
    value: i64,
    reason: Option<String>,
    /// Tên nhân viên hủy; NULL = khách tự hủy hoặc dữ liệu không ghi người hủy.
    cancelled_by: Option<String>,
    /// Giờ VN `YYYY-MM-DD HH:MM`.
    cancelled_at: String,
    /// Món đã xuống bếp trước khi hủy (BR-09).
    cooked: bool,
}

#[derive(Serialize)]
pub struct Cancellations {
    branch_id: i64,
    branch_name: String,
    from: String,
    to: String,
    page: i64,
    last_page: i64,
    /// Tổng của cả khoảng ngày, không chỉ trang đang xem.
    lines: i64,
    qty: i64,
    value: i64,
    items: Vec<Cancellation>,
}

/// GET /branches/{branch}/reports/cancellations?from&to&page — món đã hủy (mọi phiên, kể cả đang mở),
/// lọc theo ngày hủy giờ VN, mới nhất trước.
pub async fn cancellations(
    Params(branch_id): Params<i64>,
    Query(q): Query<CancellationQuery>,
) -> laravel::Result<Json<Cancellations>> {
    let (from, to) = date_range(&q.from, &q.to)?;
    let page = q.page.unwrap_or(1);
    if !(1..=100_000).contains(&page) {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("page", "page phải từ 1."),
        ));
    }
    let start = from * 86_400 - VN_OFFSET_SECS;
    let end = (to + 1) * 86_400 - VN_OFFSET_SECS;
    let offset = (page - 1) * CANCEL_PAGE;

    let branch_name = db::query!("SELECT name FROM branches WHERE id = {branch_id}")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    // Dữ liệu cũ (đóng bàn trước R-06) không có `cancelled_at` → lấy `updated_at`.
    let total = db::query!(
        "SELECT COUNT(*) AS line_count, CAST(COALESCE(SUM(oi.qty), 0) AS SIGNED) AS qty, \
                CAST(COALESCE(SUM(oi.line_total), 0) AS SIGNED) AS value \
         FROM order_items oi \
         JOIN order_batches ob ON ob.id = oi.batch_id \
         JOIN table_sessions ts ON ts.id = ob.session_id \
         WHERE ts.branch_id = {branch_id} AND oi.status = 'cancelled' \
           AND COALESCE(oi.cancelled_at, oi.updated_at) >= FROM_UNIXTIME({start}) \
           AND COALESCE(oi.cancelled_at, oi.updated_at) < FROM_UNIXTIME({end})"
    )
    .select_one()
    .await?
    .expect("COUNT luôn có một dòng");
    let lines: i64 = total.try_get("line_count")?;

    let rows = db::query!(
        "SELECT oi.id AS id, oi.item_name_snapshot AS item_name, t.name AS table_name, \
                CAST(oi.qty AS SIGNED) AS qty, CAST(oi.line_total AS SIGNED) AS value, \
                oi.cancel_reason AS reason, u.name AS cancelled_by, \
                DATE_FORMAT(DATE_ADD(COALESCE(oi.cancelled_at, oi.updated_at), INTERVAL 7 HOUR), '%Y-%m-%d %H:%i') AS at, \
                CAST(oi.cooking_at IS NOT NULL AS SIGNED) AS cooked \
         FROM order_items oi \
         JOIN order_batches ob ON ob.id = oi.batch_id \
         JOIN table_sessions ts ON ts.id = ob.session_id \
         JOIN tables t ON t.id = ts.table_id \
         LEFT JOIN users u ON u.id = oi.cancelled_by \
         WHERE ts.branch_id = {branch_id} AND oi.status = 'cancelled' \
           AND COALESCE(oi.cancelled_at, oi.updated_at) >= FROM_UNIXTIME({start}) \
           AND COALESCE(oi.cancelled_at, oi.updated_at) < FROM_UNIXTIME({end}) \
         ORDER BY COALESCE(oi.cancelled_at, oi.updated_at) DESC, oi.id DESC \
         LIMIT {CANCEL_PAGE} OFFSET {offset}"
    )
    .select()
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(Cancellation {
            id: row.try_get("id")?,
            item_name: row.try_get("item_name")?,
            table_name: row.try_get("table_name")?,
            qty: row.try_get("qty")?,
            value: row.try_get("value")?,
            reason: row.try_get("reason")?,
            cancelled_by: row.try_get("cancelled_by")?,
            cancelled_at: row.try_get("at")?,
            cooked: row.try_get::<i64>("cooked")? != 0,
        });
    }

    Ok(Json(Cancellations {
        branch_id,
        branch_name,
        from: fmt_day(from),
        to: fmt_day(to),
        page,
        last_page: ((lines + CANCEL_PAGE - 1) / CANCEL_PAGE).max(1),
        lines,
        qty: total.try_get("qty")?,
        value: total.try_get("value")?,
        items,
    }))
}

/// Một chặng phục vụ: trung bình (giây, `None` khi không có dòng món nào đủ hai mốc) và số dòng đã tính.
#[derive(Serialize)]
pub struct Stage {
    seconds: Option<i64>,
    lines: i64,
}

#[laravel::query]
pub struct ServiceTimeQuery {
    from: Option<String>,
    to: Option<String>,
}

#[derive(Serialize)]
pub struct ServiceTimes {
    branch_id: i64,
    branch_name: String,
    from: String,
    to: String,
    /// Số dòng món đã phục vụ trong khoảng.
    lines: i64,
    /// Gọi → xác nhận.
    confirm: Stage,
    /// Xác nhận → sẵn sàng.
    prepare: Stage,
    /// Sẵn sàng → phục vụ.
    serve: Stage,
    /// Gọi → phục vụ.
    total: Stage,
}

/// GET /branches/{branch}/reports/service-times?from&to — thời gian phục vụ trung bình (R-07) của món
/// `served` (mọi phiên, kể cả đang mở), lọc theo ngày phục vụ giờ VN. `created_at` của dòng món là lúc gọi.
pub async fn service_times(
    Params(branch_id): Params<i64>,
    Query(q): Query<ServiceTimeQuery>,
) -> laravel::Result<Json<ServiceTimes>> {
    let (from, to) = date_range(&q.from, &q.to)?;
    let start = from * 86_400 - VN_OFFSET_SECS;
    let end = (to + 1) * 86_400 - VN_OFFSET_SECS;

    let branch_name = db::query!("SELECT name FROM branches WHERE id = {branch_id}")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    // AVG/COUNT bỏ qua NULL: dòng thiếu mốc không tính vào chặng đó.
    let row = db::query!(
        "SELECT COUNT(*) AS line_count, \
                CAST(ROUND(AVG(TIMESTAMPDIFF(SECOND, oi.created_at, oi.confirmed_at))) AS SIGNED) AS confirm_s, \
                COUNT(TIMESTAMPDIFF(SECOND, oi.created_at, oi.confirmed_at)) AS confirm_n, \
                CAST(ROUND(AVG(TIMESTAMPDIFF(SECOND, oi.confirmed_at, oi.ready_at))) AS SIGNED) AS prepare_s, \
                COUNT(TIMESTAMPDIFF(SECOND, oi.confirmed_at, oi.ready_at)) AS prepare_n, \
                CAST(ROUND(AVG(TIMESTAMPDIFF(SECOND, oi.ready_at, oi.served_at))) AS SIGNED) AS serve_s, \
                COUNT(TIMESTAMPDIFF(SECOND, oi.ready_at, oi.served_at)) AS serve_n, \
                CAST(ROUND(AVG(TIMESTAMPDIFF(SECOND, oi.created_at, oi.served_at))) AS SIGNED) AS total_s, \
                COUNT(TIMESTAMPDIFF(SECOND, oi.created_at, oi.served_at)) AS total_n \
         FROM order_items oi \
         JOIN order_batches ob ON ob.id = oi.batch_id \
         JOIN table_sessions ts ON ts.id = ob.session_id \
         WHERE ts.branch_id = {branch_id} AND oi.status = 'served' \
           AND oi.served_at >= FROM_UNIXTIME({start}) AND oi.served_at < FROM_UNIXTIME({end})"
    )
    .select_one()
    .await?
    .expect("COUNT luôn có một dòng");

    let stage = |seconds: &str, lines: &str| -> laravel::Result<Stage> {
        Ok(Stage {
            seconds: row.try_get(seconds)?,
            lines: row.try_get(lines)?,
        })
    };

    Ok(Json(ServiceTimes {
        branch_id,
        branch_name,
        from: fmt_day(from),
        to: fmt_day(to),
        lines: row.try_get("line_count")?,
        confirm: stage("confirm_s", "confirm_n")?,
        prepare: stage("prepare_s", "prepare_n")?,
        serve: stage("serve_s", "serve_n")?,
        total: stage("total_s", "total_n")?,
    }))
}
