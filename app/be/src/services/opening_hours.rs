//! Giờ mở cửa chi nhánh (B-05): `is_open`, `next_open`, `status` (BR-07).
//!
//! Hợp đồng dữ liệu (dùng chung cho B-06 cấu hình và F-13 màn khách):
//! - `branches.opening_hours`: object khóa `mon,tue,wed,thu,fri,sat,sun`, mỗi khóa là mảng ca
//!   `{"open":"HH:MM","close":"HH:MM"}`. `close <= open` nghĩa là ca qua nửa đêm
//!   (`close == open` bị bỏ qua; `close = "00:00"` là tới nửa đêm). Khóa thiếu hoặc mảng rỗng =
//!   nghỉ cả ngày. Cột NULL hoặc không phải object = chưa cấu hình = mở cả ngày.
//! - `branches.holidays`: mảng chuỗi `"YYYY-MM-DD"` (ngày dương lịch giờ Việt Nam); phần tử lỗi bị bỏ qua.
//!
//! Múi giờ cố định Việt Nam (UTC+7). Thời điểm đầu vào là Unix giây UTC. Ca thuộc ngày bắt đầu ca:
//! ngày nghỉ chỉ chặn các ca bắt đầu trong ngày đó. Khoảng mở là [bắt đầu, kết thúc).
use serde_json::Value;
use std::collections::HashSet;

/// Chênh lệch giờ Việt Nam so với UTC (giây).
pub const VN_OFFSET_SECS: i64 = 7 * 3600;
/// Số ngày tối đa tìm giờ mở tiếp theo.
pub const NEXT_OPEN_DAYS: i64 = 14;

const DAY_SECS: i64 = 86_400;
const WEEKDAY_KEYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// Dữ liệu một chi nhánh cần để tính giờ mở cửa.
#[derive(Debug, Clone, Copy)]
pub struct BranchSchedule<'a> {
    pub status: &'a str,
    pub opening_hours: Option<&'a Value>,
    pub holidays: Option<&'a Value>,
}

/// Giờ mở cửa tiếp theo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextOpen {
    /// Unix giây UTC.
    pub at: i64,
    /// Ngày giờ Việt Nam, `YYYY-MM-DD`.
    pub date: String,
    /// Giờ Việt Nam, `HH:MM`.
    pub time: String,
    /// 1 = thứ Hai … 7 = Chủ nhật.
    pub weekday: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenStatus {
    pub open: bool,
    /// Chỉ có khi đang đóng và tìm thấy trong 14 ngày tới.
    pub next_open: Option<NextOpen>,
}

/// Số ngày kể từ 1970-01-01 của ngày dương lịch (thuật toán Howard Hinnant).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Ngược lại: (năm, tháng, ngày) từ số ngày kể từ 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Đổi thời điểm giờ Việt Nam sang Unix giây UTC (tiện cho test và gọi từ nơi khác).
pub fn vn_to_unix(y: i64, m: i64, d: i64, hh: i64, mm: i64) -> i64 {
    days_from_civil(y, m, d) * DAY_SECS + hh * 3600 + mm * 60 - VN_OFFSET_SECS
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// "YYYY-MM-DD" hợp lệ → số ngày kể từ 1970-01-01.
pub fn parse_date(s: &str) -> Option<i64> {
    let b = s.trim().as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        let part = std::str::from_utf8(&b[r]).ok()?;
        if part.bytes().all(|c| c.is_ascii_digit()) {
            part.parse().ok()
        } else {
            None
        }
    };
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    if !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m) {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

/// "HH:MM" → số phút trong ngày.
pub fn parse_hm(s: &str) -> Option<i64> {
    let (h, m) = s.trim().split_once(':')?;
    if h.len() != 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

fn holiday_set(holidays: Option<&Value>) -> HashSet<i64> {
    holidays
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).filter_map(parse_date).collect())
        .unwrap_or_default()
}

/// Ca (phút bắt đầu, phút kết thúc) của ngày `day` (số ngày epoch giờ VN); kết thúc có thể > 1440.
fn shifts_of_day(branch: &BranchSchedule, holidays: &HashSet<i64>, day: i64) -> Vec<(i64, i64)> {
    if holidays.contains(&day) {
        return Vec::new();
    }
    let Some(config) = branch.opening_hours.and_then(Value::as_object) else {
        return vec![(0, 1440)]; // chưa cấu hình = mở cả ngày
    };
    let weekday = (day + 3).rem_euclid(7) as usize; // 1970-01-01 là thứ Năm
    let mut out: Vec<(i64, i64)> = config
        .get(WEEKDAY_KEYS[weekday])
        .and_then(Value::as_array)
        .map(|shifts| {
            shifts
                .iter()
                .filter_map(|s| {
                    let open = parse_hm(s.get("open")?.as_str()?)?;
                    let close = parse_hm(s.get("close")?.as_str()?)?;
                    match close.cmp(&open) {
                        std::cmp::Ordering::Equal => None,
                        std::cmp::Ordering::Greater => Some((open, close)),
                        std::cmp::Ordering::Less => Some((open, close + 1440)),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_unstable();
    out
}

/// Chi nhánh có đang mở cửa tại `at` (Unix giây UTC) không.
pub fn is_open(branch: &BranchSchedule, at: i64) -> bool {
    if branch.status != "active" {
        return false;
    }
    let holidays = holiday_set(branch.holidays);
    let local = at + VN_OFFSET_SECS;
    let day = local.div_euclid(DAY_SECS);
    let sod = local.rem_euclid(DAY_SECS);
    // Ca của hôm nay và ca qua nửa đêm của hôm trước.
    [day - 1, day].into_iter().any(|k| {
        let rel = (day - k) * DAY_SECS + sod;
        shifts_of_day(branch, &holidays, k)
            .iter()
            .any(|&(s, e)| s * 60 <= rel && rel < e * 60)
    })
}

/// Giờ bắt đầu ca kế tiếp sau `at`, trong 14 ngày tới; `None` nếu không có / chi nhánh không hoạt động.
pub fn next_open(branch: &BranchSchedule, at: i64) -> Option<NextOpen> {
    if branch.status != "active" {
        return None;
    }
    let holidays = holiday_set(branch.holidays);
    let local = at + VN_OFFSET_SECS;
    let today = local.div_euclid(DAY_SECS);
    for k in 0..=NEXT_OPEN_DAYS {
        let day = today + k;
        for (start, _) in shifts_of_day(branch, &holidays, day) {
            let start_local = day * DAY_SECS + start * 60;
            if start_local > local {
                let (y, m, d) = civil_from_days(day);
                return Some(NextOpen {
                    at: start_local - VN_OFFSET_SECS,
                    date: format!("{y:04}-{m:02}-{d:02}"),
                    time: format!("{:02}:{:02}", start / 60, start % 60),
                    weekday: ((day + 3).rem_euclid(7) + 1) as u8,
                });
            }
        }
    }
    None
}

/// Gộp trạng thái mở/đóng và giờ mở tiếp theo (chỉ khi đóng).
pub fn status(branch: &BranchSchedule, at: i64) -> OpenStatus {
    let open = is_open(branch, at);
    OpenStatus {
        open,
        next_open: if open { None } else { next_open(branch, at) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lich_hai_chieu() {
        for z in [-1000, 0, 19_000, 20_000, 30_000] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(days_from_civil(2028, 2, 29)), (2028, 2, 29));
    }

    #[test]
    fn parse_loi() {
        assert_eq!(parse_hm("08:30"), Some(510));
        assert_eq!(parse_hm("24:00"), None);
        assert_eq!(parse_hm("8:30"), None);
        assert!(parse_date("2027-02-30").is_none());
        assert!(parse_date("2028-02-29").is_some());
        assert!(parse_date("abc").is_none());
    }
}
