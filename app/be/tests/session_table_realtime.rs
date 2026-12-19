//! RT-07: đóng bàn, chuyển bàn phát lên kênh công khai `session.{token}`.
use app::events::{TableSessionClosed, TableSessionMoved};
use app::models::User;
use laravel::broadcast;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn id(sql_result: laravel::Result<Option<i64>>) -> i64 {
    sql_result.unwrap().unwrap()
}

/// Chi nhánh + 2 bàn + phiên mở ở bàn đầu; trả (branch, session, token, [bàn]).
async fn fixture(code: &str) -> (i64, i64, String, [i64; 2]) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let branch = id(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch}, 'Sảnh', 'sanh', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let area = id(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let mut tables = [0; 2];
    for (slot, name) in tables.iter_mut().zip(["B01", "B02"]) {
        let qr = format!("tok-{code}-{name}-aaaaaaaa");
        db::query!(
            "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
             VALUES ({branch}, {area}, {name}, {name}, 4, {qr}, 1, NOW(), NOW())"
        )
        .insert()
        .await
        .unwrap();
        *slot = id(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
            .scalar::<i64>()
            .await)
        .await;
    }
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    let table = tables[0];
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let session = id(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    (branch, session, token, tables)
}

async fn login(app: &Application, branch: i64) -> TestResponse {
    let email = "staff@sora.test".to_string();
    let user = create!(User {
        name: "Thử",
        email: email.clone(),
        password: "secret-pass",
        role: "staff"
    })
    .await
    .unwrap();
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch})")
        .insert()
        .await
        .unwrap();
    let r = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    r.assert_ok();
    r
}

#[laravel::test]
async fn chuyen_ban_roi_dong_ban_phat_len_kenh_phien(app: Application) {
    let (branch, session, token, [from, to]) = fixture("rt07-a").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, branch).await;
    let post = |path: String, body: serde_json::Value| {
        let req = app
            .post(path)
            .with_cookies_from(&staff)
            .header("Accept", "application/json")
            .json(body);
        async move { req.await }
    };
    let move_path = format!("/branches/{branch}/sessions/{session}/move");
    let close_path = format!("/branches/{branch}/sessions/{session}/close");

    post(move_path.clone(), json!({"table_id": to})).await.assert_ok();
    let moved = broadcasts.broadcasted::<TableSessionMoved>();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].name, "TableSessionMoved");
    assert_eq!(moved[0].channels, [format!("session.{token}")]);
    assert_eq!(
        moved[0].payload,
        json!({"from_table_id": from, "table_id": to, "table_name": "B02"})
    );
    app.get(format!("/api/customer/sessions/{token}/orders"))
        .await
        .assert_json_path("session.table_id", to)
        .assert_json_path("session.table_name", "B02");

    post(close_path.clone(), json!({})).await.assert_ok();
    let closed = broadcasts.broadcasted::<TableSessionClosed>();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].name, "TableSessionClosed");
    assert_eq!(closed[0].channels, [format!("session.{token}")]);
    assert!(closed[0].payload.get("session_token").is_none(), "không lộ token");

    // Thao tác bị từ chối không phát thêm.
    post(close_path, json!({})).await.assert_status(409);
    post(move_path, json!({"table_id": from})).await.assert_status(409);
    assert_eq!(broadcasts.broadcasted::<TableSessionClosed>().len(), 1);
    assert_eq!(broadcasts.broadcasted::<TableSessionMoved>().len(), 1);
}

#[laravel::test]
async fn tu_dong_dong_ban_bo_trong_cung_phat_su_kien(_app: Application) {
    let (_, session, token, _) = fixture("rt07-b").await;
    db::query!("UPDATE table_sessions SET opened_at = NOW() - INTERVAL 7 HOUR WHERE id = {session}")
        .update()
        .await
        .unwrap();
    let broadcasts = broadcast::fake();

    app::console::stale_sessions().await.unwrap();

    let closed = broadcasts.broadcasted::<TableSessionClosed>();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].channels, [format!("session.{token}")]);
}
