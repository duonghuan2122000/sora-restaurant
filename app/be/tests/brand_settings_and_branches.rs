use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn migrate_tao_du_cot_brand_settings_va_branches(_app: Application) {
    let cols = db::query!(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_schema = DATABASE() AND table_name = 'brand_settings'"
    )
    .select()
    .await
    .unwrap();
    let names: Vec<String> = cols
        .iter()
        .map(|r| r.try_get::<String>("column_name").unwrap())
        .collect();
    for expected in [
        "id",
        "name",
        "logo_url",
        "cover_url",
        "brand_color",
        "created_at",
        "updated_at",
    ] {
        assert!(
            names.iter().any(|n| n == expected),
            "thiếu cột brand_settings.{expected}"
        );
    }

    let cols = db::query!(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_schema = DATABASE() AND table_name = 'branches'"
    )
    .select()
    .await
    .unwrap();
    let names: Vec<String> = cols
        .iter()
        .map(|r| r.try_get::<String>("column_name").unwrap())
        .collect();
    for expected in [
        "id",
        "code",
        "name",
        "address",
        "phone",
        "opening_hours",
        "holidays",
        "ordering_enabled",
        "auto_confirm",
        "status",
        "created_at",
        "updated_at",
    ] {
        assert!(names.iter().any(|n| n == expected), "thiếu cột branches.{expected}");
    }
}

#[laravel::test]
async fn chi_nhanh_moi_chi_voi_ma_va_ten_co_mac_dinh_dung(_app: Application) {
    db::query!("INSERT INTO branches (code, name) VALUES ('q1', 'Chi nhánh Quận 1')")
        .insert()
        .await
        .unwrap();

    let row = db::query!("SELECT ordering_enabled, auto_confirm, status FROM branches WHERE code = 'q1'")
        .select_one()
        .await
        .unwrap()
        .expect("phải tìm thấy chi nhánh vừa tạo");

    let ordering_enabled: bool = row.try_get("ordering_enabled").unwrap();
    let auto_confirm: bool = row.try_get("auto_confirm").unwrap();
    let status: String = row.try_get("status").unwrap();

    assert!(ordering_enabled, "ordering_enabled phải mặc định true");
    assert!(!auto_confirm, "auto_confirm phải mặc định false");
    assert_eq!(status, "active");
}

#[laravel::test]
async fn ma_chi_nhanh_trung_bi_tu_choi(_app: Application) {
    db::query!("INSERT INTO branches (code, name) VALUES ('q1', 'Chi nhánh Quận 1')")
        .insert()
        .await
        .unwrap();

    let result = db::query!("INSERT INTO branches (code, name) VALUES ('q1', 'Chi nhánh khác')")
        .insert()
        .await;

    assert!(result.is_err(), "mã chi nhánh trùng phải bị từ chối");
}

#[laravel::test]
async fn opening_hours_va_holidays_json_giu_nguyen_sau_khi_doc_lai(_app: Application) {
    let opening_hours = r#"{"mon":"08:00-22:00"}"#;
    let holidays = r#"["2026-01-01"]"#;

    db::query!(
        "INSERT INTO branches (code, name, opening_hours, holidays) VALUES ('q2', 'Chi nhánh Quận 2', {opening_hours}, {holidays})"
    )
    .insert()
    .await
    .unwrap();

    let row = db::query!("SELECT opening_hours, holidays FROM branches WHERE code = 'q2'")
        .select_one()
        .await
        .unwrap()
        .expect("phải tìm thấy chi nhánh vừa tạo");

    let saved_hours: serde_json::Value = row.try_get("opening_hours").unwrap();
    let saved_holidays: serde_json::Value = row.try_get("holidays").unwrap();

    assert_eq!(saved_hours, serde_json::json!({"mon": "08:00-22:00"}));
    assert_eq!(saved_holidays, serde_json::json!(["2026-01-01"]));
}
