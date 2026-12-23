//! G-01: `POST /api/customer/sessions/{token}/service-requests` — khách gọi nhân viên.
use app::events::ServiceRequestCreated;
use laravel::broadcast;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

async fn has_columns(table: &str, columns: impl laravel::db::schema::IntoColumns) -> bool {
    db::default_connection()
        .unwrap()
        .schema()
        .has_columns(table, columns)
        .await
        .unwrap()
}

async fn open_session(code: &str) -> String {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let branch: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let key = code;
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch}, 'Sảnh', {key}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let area: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table: i64 = db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    token
}

async fn close_session(token: &str) {
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE token = {token}")
        .update()
        .await
        .unwrap();
}

#[laravel::test]
async fn migrate_tao_du_cot_service_requests(_app: Application) {
    assert!(
        has_columns(
            "service_requests",
            ["id", "session_id", "type", "note", "status", "handled_by", "handled_at"]
        )
        .await,
        "thiếu cột ở bảng service_requests"
    );
}

#[laravel::test]
async fn khach_goi_nhan_vien_thanh_cong(app: Application) {
    let token = open_session("svc-q1").await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff", "note": "Xin thêm khăn giấy"}))
        .await
        .assert_status(201)
        .assert_json_path("type", "call_staff")
        .assert_json_path("status", "pending")
        .assert_json_path("note", "Xin thêm khăn giấy");
}

#[laravel::test]
async fn gui_trung_loai_dang_mo_bi_tu_choi(app: Application) {
    let token = open_session("svc-q2").await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(201);

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(409)
        .assert_json_path("code", "duplicate_request");
}

#[laravel::test]
async fn loai_khac_nhau_khong_chan_lan_nhau(app: Application) {
    let token = open_session("svc-q3").await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(201);

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "need_item", "note": "Thêm đũa"}))
        .await
        .assert_status(201);
}

#[laravel::test]
async fn gui_lai_trong_30_giay_sau_khi_da_xu_ly_xong_bi_tu_choi(app: Application) {
    let token = open_session("svc-q4").await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "other"}))
        .await
        .assert_status(201);

    db::query!("UPDATE service_requests SET status = 'resolved' WHERE type = 'other'")
        .update()
        .await
        .unwrap();

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "other"}))
        .await
        .assert_status(429)
        .assert_json_path("code", "request_cooldown");
}

#[laravel::test]
async fn gui_lai_sau_30_giay_duoc_chap_nhan(app: Application) {
    let token = open_session("svc-q5").await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "other"}))
        .await
        .assert_status(201);

    db::query!("UPDATE service_requests SET status = 'resolved' WHERE type = 'other'")
        .update()
        .await
        .unwrap();

    app.travel(31.seconds());

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "other"}))
        .await
        .assert_status(201);
}

#[laravel::test]
async fn phien_da_dong_bi_tu_choi(app: Application) {
    let token = open_session("svc-q6").await;
    close_session(&token).await;

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(409)
        .assert_json_path("code", "session_closed");
}

#[laravel::test]
async fn token_khong_hop_le_tra_loi_rieng(app: Application) {
    app.post("/api/customer/sessions/khong-ton-tai/service-requests")
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(404)
        .assert_json_path("code", "invalid_session_token");
}

#[laravel::test]
async fn vuot_rate_limit_chung_bi_tu_choi(app: Application) {
    let token = open_session("svc-q7").await;

    // Rate limit tính trên MỌI lượt gửi (kể cả bị chặn trùng/cooldown), nên gửi dồn cùng loại ngay
    // lập tức (không resolve, không cần chờ) vẫn tiêu hao hạn mức: lượt 1 thành công, 9 lượt kế bị
    // chặn trùng (`duplicate_request`) nhưng vẫn tính vào rate limit; lượt 11 vượt hạn mức 10.
    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(201);
    for _ in 0..9 {
        app.post(format!("/api/customer/sessions/{token}/service-requests"))
            .json(json!({"type": "call_staff"}))
            .await
            .assert_status(409)
            .assert_json_path("code", "duplicate_request");
    }

    app.post(format!("/api/customer/sessions/{token}/service-requests"))
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(429)
        .assert_json_path("code", "too_many_requests");
}

/// RT-11: chỉ yêu cầu tạo thành công mới phát sự kiện lên kênh của đúng chi nhánh.
#[laravel::test]
async fn goi_nhan_vien_phat_su_kien_mot_lan(app: Application) {
    let token = open_session("rt11-q1").await;
    let branch = db::query!("SELECT branch_id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let broadcasts = broadcast::fake();
    let url = format!("/api/customer/sessions/{token}/service-requests");

    app.post(url.clone())
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(201);
    app.post(url)
        .json(json!({"type": "call_staff"}))
        .await
        .assert_status(409);

    broadcasts.assert_broadcasted_times::<ServiceRequestCreated>(1);
    broadcasts.assert_broadcasted_where::<ServiceRequestCreated>(|event| {
        event.channels == [format!("private-branch.{branch}.service")]
    });
}
