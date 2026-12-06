//! F-02: `POST /api/customer/scan/{token}` — mở hoặc tham gia phiên bàn.
use laravel::db;
use laravel::testing::prelude::*;

async fn branch(code: &str, status: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, {status})")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn area(branch_id: i64, name: &str) -> i64 {
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch_id}, {name}, {key}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM areas WHERE branch_id = {branch_id} AND name_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn table(branch_id: i64, area_id: i64, qr_token: &str, active: bool) -> i64 {
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch_id}, {area_id}, 'B01', 'b01', 4, {qr_token}, {active}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM tables WHERE qr_token = {qr_token}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn open_session_count(table_id: i64) -> i64 {
    db::query!("SELECT COUNT(*) FROM table_sessions WHERE table_id = {table_id} AND status = 'open'")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn quet_qr_hop_le_tao_phien_moi(app: Application) {
    let b = branch("scan-q1", "active").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-moi-aaaaaaaaaaaa", true).await;

    app.post("/api/customer/scan/tok-scan-moi-aaaaaaaaaaaa")
        .await
        .assert_status(201)
        .assert_json_path("branch.code", "scan-q1")
        .assert_json_path("table.name", "B01")
        .assert_json_path("session.status", "open")
        .assert_json_path("joined", false);

    assert_eq!(open_session_count(t).await, 1, "phải tạo đúng 1 phiên open");
}

#[laravel::test]
async fn quet_lai_cung_qr_tham_gia_dung_phien_dang_mo(app: Application) {
    let b = branch("scan-q2", "active").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-lap-aaaaaaaaaaaa", true).await;

    let first = app.post("/api/customer/scan/tok-scan-lap-aaaaaaaaaaaa").await;
    first.assert_status(201);
    let first_token = first.json()["session"]["token"].as_str().unwrap().to_owned();

    let second = app.post("/api/customer/scan/tok-scan-lap-aaaaaaaaaaaa").await;
    second
        .assert_status(200)
        .assert_json_path("joined", true)
        .assert_json_path("session.token", first_token.clone());

    assert_eq!(open_session_count(t).await, 1, "không được tạo phiên thứ hai");
}

#[laravel::test]
async fn ban_co_phien_da_dong_van_tao_phien_moi(app: Application) {
    let b = branch("scan-q3", "active").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-dong-aaaaaaaaaaaa", true).await;
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, closed_at, created_at, updated_at) \
         VALUES ({b}, {t}, 'old-closed-session-token', 'closed', NOW(), NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();

    let response = app.post("/api/customer/scan/tok-scan-dong-aaaaaaaaaaaa").await;
    response.assert_status(201).assert_json_path("joined", false);
    let new_token = response.json()["session"]["token"].as_str().unwrap().to_owned();
    assert_ne!(new_token, "old-closed-session-token");
    assert_eq!(open_session_count(t).await, 1);
}

#[laravel::test]
async fn ma_qr_khong_ton_tai_tra_loi_rieng(app: Application) {
    app.post("/api/customer/scan/khong-ton-tai-abcdefgh")
        .await
        .assert_status(404)
        .assert_json_path("code", "invalid_qr_token");
}

#[laravel::test]
async fn ban_tat_tra_loi_rieng_khong_tao_phien(app: Application) {
    let b = branch("scan-q4", "active").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-tat-aaaaaaaaaaaa", false).await;

    app.post("/api/customer/scan/tok-scan-tat-aaaaaaaaaaaa")
        .await
        .assert_status(409)
        .assert_json_path("code", "table_inactive");

    assert_eq!(open_session_count(t).await, 0);
}

#[laravel::test]
async fn chi_nhanh_tam_dong_tra_loi_rieng_khong_tao_phien(app: Application) {
    let b = branch("scan-q5", "paused").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-pause-aaaaaaaaaaaa", true).await;

    app.post("/api/customer/scan/tok-scan-pause-aaaaaaaaaaaa")
        .await
        .assert_status(409)
        .assert_json_path("code", "branch_unavailable");

    assert_eq!(open_session_count(t).await, 0);
}

#[laravel::test]
async fn chi_nhanh_da_dong_han_tra_loi_rieng_khong_tao_phien(app: Application) {
    let b = branch("scan-q6", "closed").await;
    let a = area(b, "Sảnh").await;
    let t = table(b, a, "tok-scan-closed-aaaaaaaaaaaa", true).await;

    app.post("/api/customer/scan/tok-scan-closed-aaaaaaaaaaaa")
        .await
        .assert_status(409)
        .assert_json_path("code", "branch_unavailable");

    assert_eq!(open_session_count(t).await, 0);
}
