//! B-05: `is_open` / `next_open` theo giờ Việt Nam, qua nửa đêm, ngày nghỉ (BR-07).
use app::services::opening_hours::{BranchSchedule, is_open, next_open, status, vn_to_unix};
use serde_json::{Value, json};

fn branch<'a>(hours: Option<&'a Value>, holidays: Option<&'a Value>) -> BranchSchedule<'a> {
    BranchSchedule {
        status: "active",
        opening_hours: hours,
        holidays,
    }
}

// 2027-02-01 là thứ Hai.
fn at(d: i64, hh: i64, mm: i64) -> i64 {
    vn_to_unix(2027, 2, d, hh, mm)
}

fn weekly() -> Value {
    json!({
        "mon": [{"open": "08:00", "close": "22:00"}],
        "tue": [{"open": "08:00", "close": "14:00"}, {"open": "17:00", "close": "22:00"}],
        "wed": [{"open": "08:00", "close": "22:00"}],
        "thu": [{"open": "18:00", "close": "02:00"}],
        "fri": [{"open": "08:00", "close": "22:00"}],
        "sat": [{"open": "08:00", "close": "22:00"}]
    })
}

#[test]
fn trong_gio_va_bien() {
    let h = weekly();
    let b = branch(Some(&h), None);
    assert!(is_open(&b, at(1, 10, 0)));
    assert!(is_open(&b, at(1, 8, 0)));
    assert!(!is_open(&b, at(1, 7, 59)));
    assert!(is_open(&b, at(1, 21, 59)));
    assert!(!is_open(&b, at(1, 22, 0)));
    let n = next_open(&b, at(1, 7, 59)).unwrap();
    assert_eq!(
        (n.date.as_str(), n.time.as_str(), n.weekday),
        ("2027-02-01", "08:00", 1)
    );
    assert_eq!(n.at, at(1, 8, 0));
}

#[test]
fn gio_utc_quy_doi_sang_gio_vn() {
    let h = weekly();
    let b = branch(Some(&h), None);
    // 01:00 UTC thứ Hai = 08:00 giờ VN.
    let monday_0100_utc = at(1, 8, 0);
    assert_eq!(monday_0100_utc % 86_400, 3600);
    assert!(is_open(&b, monday_0100_utc));
    assert!(!is_open(&b, monday_0100_utc - 1));
}

#[test]
fn qua_nua_dem() {
    let h = weekly();
    let b = branch(Some(&h), None);
    // Thứ Năm 4/2: 18:00–02:00.
    assert!(is_open(&b, at(4, 23, 0)));
    assert!(is_open(&b, at(5, 1, 0))); // 01:00 thứ Sáu vẫn thuộc ca thứ Năm
    assert!(is_open(&b, at(5, 1, 59)));
    // Thứ Sáu 08:00 mới mở lại; 02:00 đã đóng.
    assert!(!is_open(&b, at(5, 2, 0)));
    assert!(!is_open(&b, at(4, 17, 59)));
}

#[test]
fn nhieu_ca_va_ngay_khong_co_ca() {
    let h = weekly();
    let b = branch(Some(&h), None);
    assert!(!is_open(&b, at(2, 15, 0)));
    assert_eq!(next_open(&b, at(2, 15, 0)).unwrap().time, "17:00");
    // Chủ nhật 7/2 không có ca → thứ Hai 8/2 08:00.
    assert!(!is_open(&b, at(7, 12, 0)));
    let n = next_open(&b, at(7, 12, 0)).unwrap();
    assert_eq!(
        (n.date.as_str(), n.time.as_str(), n.weekday),
        ("2027-02-08", "08:00", 1)
    );
}

#[test]
fn ngay_nghi() {
    let h = weekly();
    let hol = json!(["2027-02-03", "khong-phai-ngay", "2027-02-30"]);
    let b = branch(Some(&h), Some(&hol));
    assert!(!is_open(&b, at(3, 10, 0)));
    assert!(is_open(&b, at(2, 17, 30)));
    // Sau thứ Ba tối, ngày nghỉ thứ Tư bị bỏ qua → thứ Năm 18:00.
    let n = next_open(&b, at(2, 22, 0)).unwrap();
    assert_eq!((n.date.as_str(), n.time.as_str()), ("2027-02-04", "18:00"));
}

#[test]
fn ca_dem_truoc_ngay_nghi_van_chay_het_ca() {
    let h = weekly();
    let hol = json!(["2027-02-05"]); // thứ Sáu nghỉ
    let b = branch(Some(&h), Some(&hol));
    assert!(is_open(&b, at(5, 1, 0)));
    assert!(!is_open(&b, at(5, 10, 0)));
}

#[test]
fn chua_cau_hinh_mo_ca_ngay_tru_ngay_nghi() {
    let hol = json!(["2027-02-03"]);
    let b = branch(None, Some(&hol));
    assert!(is_open(&b, at(1, 3, 0)));
    assert!(!is_open(&b, at(3, 12, 0)));
    let n = next_open(&b, at(3, 12, 0)).unwrap();
    assert_eq!((n.date.as_str(), n.time.as_str()), ("2027-02-04", "00:00"));
    // Không phải object → coi như chưa cấu hình.
    let bad = json!("rac");
    assert!(is_open(&branch(Some(&bad), None), at(1, 3, 0)));
}

#[test]
fn trang_thai_tam_dong() {
    let h = weekly();
    for s in ["paused", "closed"] {
        let b = BranchSchedule {
            status: s,
            opening_hours: Some(&h),
            holidays: None,
        };
        assert!(!is_open(&b, at(1, 10, 0)));
        assert_eq!(next_open(&b, at(1, 10, 0)), None);
    }
}

#[test]
fn khong_co_ca_trong_14_ngay() {
    let h = json!({});
    let b = branch(Some(&h), None);
    assert!(!is_open(&b, at(1, 10, 0)));
    assert_eq!(next_open(&b, at(1, 10, 0)), None);
    let s = status(&b, at(1, 10, 0));
    assert!(!s.open && s.next_open.is_none());
}

#[test]
fn du_lieu_hong_khong_gay_loi() {
    let h = json!({
        "mon": [
            {"open": "25:00", "close": "22:00"},
            {"open": "08:00"},
            {"open": "09:00", "close": "09:00"},
            "rac",
            {"open": "10:00", "close": "12:00"}
        ],
        "tue": "khong-phai-mang"
    });
    let hol = json!("khong-phai-mang");
    let b = branch(Some(&h), Some(&hol));
    assert!(!is_open(&b, at(1, 9, 0)));
    assert!(is_open(&b, at(1, 11, 0)));
    assert!(!is_open(&b, at(2, 11, 0)));
}

#[test]
fn status_khi_mo_khong_co_next_open() {
    let h = weekly();
    let b = branch(Some(&h), None);
    let s = status(&b, at(1, 10, 0));
    assert!(s.open && s.next_open.is_none());
}

#[test]
fn nam_nhuan_va_chuyen_nam() {
    let h = json!({"tue": [{"open": "08:00", "close": "10:00"}], "mon": []});
    let b = branch(Some(&h), None);
    // 2028-02-28 là thứ Hai; thứ Ba 2028-02-29 tồn tại.
    let n = next_open(&b, vn_to_unix(2028, 2, 28, 12, 0)).unwrap();
    assert_eq!(n.date, "2028-02-29");
    // Chuyển năm: 2026-12-31 (thứ Năm) 23:00 → thứ Ba 2027-01-05.
    let n = next_open(&b, vn_to_unix(2026, 12, 31, 23, 0)).unwrap();
    assert_eq!(n.date, "2027-01-05");
}
