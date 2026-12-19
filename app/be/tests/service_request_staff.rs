//! G-03: nhân viên xem và xử lý yêu cầu gọi nhân viên (`/branches/{branch}/service-requests`).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn one(q: laravel::Result<Option<i64>>) -> i64 {
    q.unwrap().unwrap()
}

/// Chi nhánh + khu vực + bàn B01 có phiên đang mở; trả (branch_id, session_id, table_id).
async fn fixture(code: &str) -> (i64, i64, i64) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let branch = one(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    let key = format!("kv-{code}");
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch}, {code}, {key}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let area = one(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = one(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await)
    .await;
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let session = one(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    (branch, session, table)
}

async fn insert_request(session: i64, kind: &str, note: &str, created_offset_minutes: i64) -> i64 {
    db::query!(
        "INSERT INTO service_requests (session_id, type, note, status, created_at, updated_at) \
         VALUES ({session}, {kind}, {note}, 'pending', NOW() - INTERVAL {created_offset_minutes} MINUTE, NOW())"
    )
    .insert()
    .await
    .unwrap();
    one(
        db::query!("SELECT id FROM service_requests WHERE session_id = {session} AND note = {note}")
            .scalar::<i64>()
            .await,
    )
    .await
}

async fn login(app: &Application, email: &str, role: &str, branches: &[i64]) -> (TestResponse, i64) {
    let user = create!(User {
        name: "NV",
        email: email.to_owned(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    for b in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {b})")
            .insert()
            .await
            .unwrap();
    }
    let s = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    s.assert_ok();
    (s, user.id)
}

async fn get_list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/service-requests"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn act(app: &Application, s: &TestResponse, branch: i64, id: i64, action: &str) -> TestResponse {
    app.post(format!("/branches/{branch}/service-requests/{id}/{action}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn danh_sach_loc_chi_nhanh_phien_mo_va_xep_cu_nhat_truoc(app: Application) {
    let (branch, session, _) = fixture("g03-a").await;
    let (other, other_session, _) = fixture("g03-b").await;
    let old = insert_request(session, "call_staff", "cu", 10).await;
    let new = insert_request(session, "other", "moi", 1).await;
    insert_request(other_session, "call_staff", "khac-cn", 5).await;
    // Yêu cầu của phiên đã đóng không được liệt kê.
    let closed_session = {
        let token = "sess-g03-a-closed-aaaaaaaaaaaa";
        db::query!(
            "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, closed_at, created_at, updated_at) \
             VALUES ({branch}, (SELECT id FROM tables WHERE branch_id = {branch} LIMIT 1), {token}, 'closed', NOW(), NOW(), NOW(), NOW())"
        )
        .insert()
        .await
        .unwrap();
        one(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
            .scalar::<i64>()
            .await)
        .await
    };
    insert_request(closed_session, "call_staff", "da-dong", 20).await;

    let (s, _) = login(&app, "staff-g03-a@sora.test", "staff", &[branch]).await;
    let r = get_list(&app, &s, branch).await;
    r.assert_ok();
    let list = r.json();
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert_eq!(list[0]["id"], old);
    assert_eq!(list[0]["type"], "call_staff");
    assert_eq!(list[0]["note"], "cu");
    assert_eq!(list[0]["table_name"], "B01");
    assert_eq!(list[0]["status"], "pending");
    assert!(list[0]["created_at"].is_string());
    assert!(list[0]["handled_by"].is_null());
    assert_eq!(list[1]["id"], new);
    assert_eq!(list[1]["type"], "other");

    // Bếp và nhân viên chi nhánh khác bị chặn.
    let (kitchen, _) = login(&app, "bep-g03@sora.test", "kitchen", &[branch]).await;
    assert_eq!(get_list(&app, &kitchen, branch).await.status().as_u16(), 403);
    let (staff_other, _) = login(&app, "staff-g03-b@sora.test", "staff", &[other]).await;
    assert_eq!(get_list(&app, &staff_other, branch).await.status().as_u16(), 403);
}

#[laravel::test]
async fn tiep_nhan_ghi_nguoi_xu_ly_va_hoan_tat_doi_sat_ban(app: Application) {
    let (branch, session, _) = fixture("g03-c").await;
    let req = insert_request(session, "call_staff", "goi-nv", 1).await;
    let (s, uid) = login(&app, "staff-g03-c@sora.test", "staff", &[branch]).await;

    let map = app
        .get(format!("/branches/{branch}/table-map"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await;
    map.assert_ok();
    assert_eq!(map.json()[0]["tables"][0]["status"], "calling");

    let r = act(&app, &s, branch, req, "acknowledge").await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "acknowledged");
    assert_eq!(r.json()["handled_by"], uid);
    assert!(r.json()["handled_at"].is_string());
    let row = db::query!(
        "SELECT status, handled_by, CAST(handled_at AS CHAR) AS handled_at FROM service_requests WHERE id = {req}"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "acknowledged");
    assert_eq!(row.try_get::<Option<i64>>("handled_by").unwrap(), Some(uid));
    assert!(row.try_get::<Option<String>>("handled_at").unwrap().is_some());

    // Vẫn còn trong danh sách đang mở, nhưng bàn thôi báo đang gọi nhân viên.
    let list = get_list(&app, &s, branch).await;
    list.assert_ok();
    assert_eq!(list.json()[0]["status"], "acknowledged");
    assert_eq!(list.json()[0]["handled_by_name"], "NV");
    let map = app
        .get(format!("/branches/{branch}/table-map"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await;
    assert_ne!(map.json()[0]["tables"][0]["status"], "calling");

    // Xử lý xong → biến mất khỏi danh sách; thao tác lặp lại bị từ chối, handled_by không đổi.
    let r = act(&app, &s, branch, req, "resolve").await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "resolved");
    let list = get_list(&app, &s, branch).await;
    assert_eq!(list.json().as_array().unwrap().len(), 0);

    let (other, other_uid) = login(&app, "staff2-g03-c@sora.test", "staff", &[branch]).await;
    let again = act(&app, &other, branch, req, "resolve").await;
    assert_eq!(again.status().as_u16(), 409);
    assert_eq!(again.json()["code"], "request_resolved");
    let again = act(&app, &other, branch, req, "acknowledge").await;
    assert_eq!(again.status().as_u16(), 409);
    assert_eq!(again.json()["code"], "request_not_pending");
    let by = db::query!("SELECT handled_by FROM service_requests WHERE id = {req}")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(by, Some(uid));
    assert_ne!(by, Some(other_uid));
}

#[laravel::test]
async fn xu_ly_xong_truc_tiep_tu_pending(app: Application) {
    let (branch, session, _) = fixture("g03-d").await;
    let req = insert_request(session, "need_item", "them-da", 1).await;
    let (s, uid) = login(&app, "staff-g03-d@sora.test", "staff", &[branch]).await;

    let r = act(&app, &s, branch, req, "resolve").await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "resolved");
    assert_eq!(r.json()["handled_by"], uid);
    let status = db::query!("SELECT status FROM service_requests WHERE id = {req}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(status.as_deref(), Some("resolved"));
}

#[laravel::test]
async fn yeu_cau_chi_nhanh_khac_tra_404_va_phien_dong_bi_tu_choi(app: Application) {
    let (branch, _, _) = fixture("g03-e").await;
    let (other, other_session, _) = fixture("g03-f").await;
    let other_req = insert_request(other_session, "call_staff", "cn-khac", 1).await;
    // Manager được giao cả hai chi nhánh nhưng gọi nhầm chi nhánh cho yêu cầu của chi nhánh kia → 404.
    let (mgr, _) = login(&app, "mgr-g03@sora.test", "manager", &[branch, other]).await;
    let r = act(&app, &mgr, branch, other_req, "acknowledge").await;
    assert_eq!(r.status().as_u16(), 404);

    // Yêu cầu của phiên đã đóng không xử lý được.
    let (branch2, session2, _) = fixture("g03-g").await;
    let req2 = insert_request(session2, "call_staff", "dong", 1).await;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE id = {session2}")
        .update()
        .await
        .unwrap();
    let (s2, _) = login(&app, "staff-g03-g@sora.test", "staff", &[branch2]).await;
    let r = act(&app, &s2, branch2, req2, "acknowledge").await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");
}

#[laravel::test]
async fn hai_nhan_vien_dong_thoi_chi_mot_nguoi_thang(app: Application) {
    let (branch, session, _) = fixture("g03-h").await;
    let req = insert_request(session, "call_staff", "dong-thoi", 1).await;
    let (s1, uid1) = login(&app, "staff1-g03-h@sora.test", "staff", &[branch]).await;
    let (s2, uid2) = login(&app, "staff2-g03-h@sora.test", "staff", &[branch]).await;

    let (r1, r2) = tokio::join!(
        act(&app, &s1, branch, req, "acknowledge"),
        act(&app, &s2, branch, req, "acknowledge"),
    );
    let codes = [r1.status().as_u16(), r2.status().as_u16()];
    assert_eq!(
        codes.iter().filter(|c| **c == 200).count(),
        1,
        "chỉ một người thắng: {codes:?}"
    );
    assert_eq!(
        codes.iter().filter(|c| **c == 409).count(),
        1,
        "người thua nhận 409: {codes:?}"
    );

    let winner = if r1.status().as_u16() == 200 { uid1 } else { uid2 };
    let by = db::query!("SELECT handled_by FROM service_requests WHERE id = {req}")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(by, Some(winner));
}
