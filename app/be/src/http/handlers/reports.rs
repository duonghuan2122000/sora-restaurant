//! Báo cáo (làn R). R-01: doanh thu theo ngày của một chi nhánh.
//! "Doanh thu" = tổng `line_total` món `served` của phiên bàn `closed` (docs/nghiep-vu.md mục 9).
//! Quyền (Owner/Manager, Manager chỉ chi nhánh được giao) kiểm bởi route (`require_roles` + `require_branch`).
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::services::opening_hours::{VN_OFFSET_SECS, civil_from_days, parse_date};

/// Số ngày tối đa của một lần xem.
const MAX_DAYS: i64 = 92;
/// Mặc định: 7 ngày gần nhất tính cả hôm nay.
const DEFAULT_DAYS: i64 = 7;

#[laravel::query]
pub struct RevenueQuery {
    from: Option<String>,
    to: Option<String>,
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

/// GET /branches/{branch}/reports/revenue?from=YYYY-MM-DD&to=YYYY-MM-DD
pub async fn revenue(Params(branch_id): Params<i64>, Query(q): Query<RevenueQuery>) -> laravel::Result<Json<Revenue>> {
    let today = (laravel::now().timestamp().as_second() + VN_OFFSET_SECS).div_euclid(86_400);
    let mut errors = InvalidInput::new();
    let mut day = |key: &'static str, value: &Option<String>, default: i64| match value {
        None => default,
        Some(s) => parse_date(s).unwrap_or_else(|| {
            errors = std::mem::take(&mut errors).with(key, "Ngày phải có dạng YYYY-MM-DD.");
            default
        }),
    };
    let to = day("to", &q.to, today);
    let from = day("from", &q.from, to - (DEFAULT_DAYS - 1));
    if errors.is_empty() && from > to {
        errors = errors.with("from", "Ngày bắt đầu phải trước hoặc bằng ngày kết thúc.");
    } else if errors.is_empty() && to - from + 1 > MAX_DAYS {
        errors = errors.with("to", format!("Khoảng xem tối đa {MAX_DAYS} ngày."));
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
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
    let days = (from..=to)
        .map(|n| {
            let date = fmt_day(n);
            let (s, i, r) = by_date.get(&date).copied().unwrap_or_default();
            (ts, ti, tr) = (ts + s, ti + i, tr + r);
            Day {
                date,
                totals: totals(s, i, r),
            }
        })
        .collect();

    Ok(Json(Revenue {
        branch_id,
        from: fmt_day(from),
        to: fmt_day(to),
        days,
        totals: totals(ts, ti, tr),
    }))
}
