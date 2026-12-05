//! Kiểm tra và chuẩn hóa giờ mở cửa theo thứ + ngày nghỉ của chi nhánh (B-06).
//! Dạng lưu theo hợp đồng B-05 (`services::opening_hours`).
use serde_json::{Map, Value, json};

use super::opening_hours::{parse_date, parse_hm};

pub const WEEKDAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
pub const MAX_SHIFTS_PER_DAY: usize = 4;
pub const MAX_HOLIDAYS: usize = 400;

fn hm(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Chuẩn hóa một ca; trả (phút bắt đầu, phút kết thúc) để kiểm chồng lấn.
fn clean_shift(shift: &Value) -> Result<(i64, i64), &'static str> {
    let read = |key: &str| shift.get(key).and_then(Value::as_str).and_then(parse_hm);
    let (Some(open), Some(close)) = (read("open"), read("close")) else {
        return Err("Mỗi ca cần giờ mở và giờ đóng dạng HH:MM (00:00–23:59).");
    };
    if open == close {
        return Err("Giờ mở và giờ đóng không được trùng nhau.");
    }
    Ok((open, close))
}

/// `null` = chưa cấu hình (mở cả ngày). Object: khóa chỉ gồm `mon…sun`, mỗi khóa là mảng ca;
/// kết quả luôn đủ 7 khóa (ngày thiếu = mảng rỗng = nghỉ), ca sắp theo giờ mở.
/// Lỗi trả theo khóa (`opening_hours` hoặc `opening_hours.<thứ>`).
pub fn clean_opening_hours(value: Option<&Value>) -> Result<Option<Value>, Vec<(String, &'static str)>> {
    let object = match value {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(o)) => o,
        Some(_) => return Err(vec![("opening_hours".into(), "Giờ mở cửa phải là object theo thứ.")]),
    };
    let mut errors = Vec::new();
    for key in object.keys() {
        if !WEEKDAYS.contains(&key.as_str()) {
            errors.push((
                format!("opening_hours.{key}"),
                "Thứ không hợp lệ (dùng mon, tue, wed, thu, fri, sat, sun).",
            ));
        }
    }
    let mut out = Map::new();
    for day in WEEKDAYS {
        let key = format!("opening_hours.{day}");
        let shifts = match object.get(day) {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(a)) => a.clone(),
            Some(_) => {
                errors.push((key, "Các ca trong ngày phải là một mảng."));
                continue;
            }
        };
        if shifts.len() > MAX_SHIFTS_PER_DAY {
            errors.push((key, "Tối đa 4 ca mỗi ngày."));
            continue;
        }
        let mut parsed = Vec::new();
        let mut bad = None;
        for shift in &shifts {
            match clean_shift(shift) {
                Ok(p) => parsed.push(p),
                Err(m) => {
                    bad = Some(m);
                    break;
                }
            }
        }
        if let Some(m) = bad {
            errors.push((key, m));
            continue;
        }
        parsed.sort_unstable();
        // Ca qua nửa đêm (close <= open) kéo dài tới close + 24h; hai ca của cùng ngày không được chồng nhau.
        let end = |&(o, c): &(i64, i64)| if c <= o { c + 1440 } else { c };
        if parsed.windows(2).any(|w| end(&w[0]) > w[1].0) {
            errors.push((key, "Các ca trong cùng một ngày không được chồng lên nhau."));
            continue;
        }
        let list: Vec<Value> = parsed
            .iter()
            .map(|&(o, c)| json!({"open": hm(o), "close": hm(c)}))
            .collect();
        out.insert(day.to_owned(), Value::Array(list));
    }
    if errors.is_empty() {
        Ok(Some(Value::Object(out)))
    } else {
        Err(errors)
    }
}

/// Mảng `"YYYY-MM-DD"` hợp lệ; bỏ trùng, sắp tăng dần. `null`/thiếu = không có ngày nghỉ.
pub fn clean_holidays(value: Option<&Value>) -> Result<Vec<String>, &'static str> {
    let list = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(a)) => a,
        Some(_) => return Err("Ngày nghỉ phải là một danh sách ngày."),
    };
    if list.len() > MAX_HOLIDAYS {
        return Err("Tối đa 400 ngày nghỉ.");
    }
    let mut days = Vec::new();
    for item in list {
        let Some(text) = item.as_str() else {
            return Err("Mỗi ngày nghỉ phải có dạng YYYY-MM-DD.");
        };
        let Some(n) = parse_date(text) else {
            return Err("Ngày nghỉ không hợp lệ, cần dạng YYYY-MM-DD (ví dụ 2026-01-01).");
        };
        days.push((n, text.trim().to_owned()));
    }
    days.sort_unstable();
    days.dedup_by(|a, b| a.0 == b.0);
    Ok(days.into_iter().map(|(_, s)| s).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gio_hop_le_duoc_chuan_hoa_du_7_ngay() {
        let v = json!({"mon": [{"open": "17:00", "close": "22:00"}, {"open": "08:00", "close": "12:00"}]});
        let out = clean_opening_hours(Some(&v)).unwrap().unwrap();
        assert_eq!(out["mon"][0]["open"], "08:00");
        assert_eq!(out["mon"][1]["open"], "17:00");
        assert_eq!(out["tue"], json!([]));
        assert_eq!(out.as_object().unwrap().len(), 7);
        assert_eq!(clean_opening_hours(None).unwrap(), None);
        assert_eq!(clean_opening_hours(Some(&Value::Null)).unwrap(), None);
    }

    #[test]
    fn ca_sai_bi_tu_choi_theo_thu() {
        let bad = [
            json!({"mon": [{"open": "25:00", "close": "22:00"}]}),
            json!({"mon": [{"open": "08:00", "close": "08:00"}]}),
            json!({"mon": [{"open": "08:00", "close": "12:00"}, {"open": "11:00", "close": "14:00"}]}),
            json!({"mon": [{"open": "18:00", "close": "02:00"}, {"open": "23:00", "close": "23:30"}]}),
            json!({"mon": "08:00-22:00"}),
            json!({"xyz": []}),
        ];
        for v in bad {
            assert!(clean_opening_hours(Some(&v)).is_err(), "{v}");
        }
        assert!(clean_opening_hours(Some(&json!([]))).is_err());
        let ok = json!({"fri": [{"open": "18:00", "close": "02:00"}]});
        assert!(clean_opening_hours(Some(&ok)).is_ok());
    }

    #[test]
    fn ngay_nghi() {
        let v = json!(["2026-02-17", "2026-01-01", "2026-01-01"]);
        assert_eq!(clean_holidays(Some(&v)).unwrap(), ["2026-01-01", "2026-02-17"]);
        for bad in [json!(["2026-02-30"]), json!(["01/01/2026"]), json!([1]), json!("x")] {
            assert!(clean_holidays(Some(&bad)).is_err(), "{bad}");
        }
        assert!(clean_holidays(None).unwrap().is_empty());
    }
}
