//! R-01: `GET /branches/{id}/reports/revenue` — doanh thu theo ngày (giờ VN) của chi nhánh.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_as(app: &Application, role: &str) -> (User, TestResponse) {
    let user = create!(User {
        name: "Người thử",
        email: format!("{role}@sora.test"),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    let r = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": "secret-pass"}))
        .await;
    r.assert_ok();
    (user, r)
}

async fn get(app: &Application, s: &TestResponse, id: i64, query: &str) -> TestResponse {
    app.get(format!("/branches/{id}/reports/revenue{query}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

/// Chi nhánh có 1 bàn + 1 món; trả (branch, table, item).
async fn branch(code: &str) -> (i64, i64, i64) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let b: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({b}, 'Sảnh', 'sanh', 1, NOW(), NOW())")
        .insert().await.unwrap();
    let a: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {b}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let qr = format!("qr-{code}-aaaaaaaaaaaa");
    db::query!("INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) VALUES ({b}, {a}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())")
        .insert().await.unwrap();
    let t: i64 = db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let c: i64 = db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({c}, {code}, {code}, 1000, NOW(), NOW())")
        .insert().await.unwrap();
    let i: i64 = db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    (b, t, i)
}

/// Phiên đóng lúc `closed_ts` (Unix giây UTC) với các dòng (qty, line_total, status).
async fn session(b: i64, t: i64, item: i64, key: &str, status: &str, closed_ts: i64, lines: &[(i32, i64, &str)]) {
    let token = format!("sess-{key}-aaaaaaaaaaaaaaaa");
    db::query!("INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, closed_at, created_at, updated_at) VALUES ({b}, {t}, {token}, {status}, FROM_UNIXTIME({closed_ts}), FROM_UNIXTIME({closed_ts}), NOW(), NOW())")
        .insert().await.unwrap();
    let s: i64 = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({s}, {key}, NOW(), NOW())")
        .insert().await.unwrap();
    let batch: i64 = db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    for &(qty, total, st) in lines {
        db::query!("INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, created_at, updated_at) VALUES ({batch}, {item}, 'x', 1000, {qty}, {total}, {st}, NOW(), NOW())")
            .insert().await.unwrap();
    }
}

/// Unix giây của `hh:00` giờ VN, `days_ago` ngày trước hôm nay (giờ VN).
fn vn_ts(days_ago: i64, hh: i64) -> i64 {
    let today = (laravel::now().timestamp().as_second() + 7 * 3600).div_euclid(86_400);
    (today - days_ago) * 86_400 + hh * 3600 - 7 * 3600
}

#[laravel::test]
async fn doanh_thu_chi_tinh_mon_served_cua_phien_closed(app: Application) {
    let (a, ta, ia) = branch("sora-a").await;
    let (b, tb, ib) = branch("sora-b").await;
    // Hôm nay: 2 phiên đóng (một toàn món hủy... một có món hủy) + 1 phiên chưa đóng; 23:30 VN hôm qua.
    session(
        a,
        ta,
        ia,
        "a1",
        "closed",
        vn_ts(0, 10),
        &[(2, 200, "served"), (1, 50, "cancelled")],
    )
    .await;
    session(a, ta, ia, "a2", "closed", vn_ts(0, 11), &[(1, 100, "cancelled")]).await;
    session(a, ta, ia, "a3", "open", vn_ts(0, 12), &[(1, 999, "served")]).await;
    session(a, ta, ia, "a4", "closed", vn_ts(1, 23) + 1800, &[(3, 300, "served")]).await;
    session(b, tb, ib, "b1", "closed", vn_ts(0, 10), &[(1, 7777, "served")]).await;

    let (_, s) = login_as(&app, "owner").await;
    get(&app, &s, a, "?from=").await.assert_ok();
    get(&app, &s, a, "")
        .await
        .assert_ok()
        .assert_json_path("days.6.revenue", 200)
        .assert_json_path("days.6.sessions", 2)
        .assert_json_path("days.6.items", 2)
        .assert_json_path("days.6.avg_per_session", 100)
        .assert_json_path("days.5.revenue", 300) // 23:30 VN hôm qua không lẫn sang hôm nay
        .assert_json_path("days.0.revenue", 0) // ngày trống
        .assert_json_path("totals.revenue", 500)
        .assert_json_path("totals.sessions", 3);
}

#[laravel::test]
async fn phan_quyen_va_validate(app: Application) {
    let (a, _, _) = branch("sora-a").await;
    let (b, _, _) = branch("sora-b").await;
    let (manager, s) = login_as(&app, "manager").await;
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({manager.id}, {a})")
        .insert()
        .await
        .unwrap();
    get(&app, &s, a, "").await.assert_ok();
    get(&app, &s, b, "").await.assert_forbidden();
    get(&app, &s, a, "?from=2026-12-10&to=2026-12-01")
        .await
        .assert_unprocessable();
    get(&app, &s, a, "?from=abc").await.assert_unprocessable();
    get(&app, &s, a, "?from=2026-01-01&to=2026-12-01")
        .await
        .assert_unprocessable();

    let (_, staff) = login_as(&app, "staff").await;
    get(&app, &staff, a, "").await.assert_forbidden();
    app.get(format!("/branches/{a}/reports/revenue"))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn gom_theo_tuan_va_thang(app: Application) {
    let (a, ta, ia) = branch("sora-a").await;
    // Phiên hôm nay và 40 ngày trước → khác tháng/tuần khi xem 92 ngày.
    session(a, ta, ia, "w1", "closed", vn_ts(0, 10), &[(2, 100, "served")]).await;
    session(a, ta, ia, "w2", "closed", vn_ts(40, 10), &[(1, 500, "served")]).await;
    let (_, s) = login_as(&app, "owner").await;
    let today = (laravel::now().timestamp().as_second() + 7 * 3600).div_euclid(86_400);
    let (from, to) = (today - 60, today);
    let q = |g: &str| format!("?from={}&to={}&group={g}", ymd(from), ymd(to));
    let day = get(&app, &s, a, &q("day")).await.assert_ok().json();
    assert_eq!(day["days"].as_array().unwrap().len(), 61);
    for g in ["week", "month"] {
        let v = get(&app, &s, a, &q(g)).await.assert_ok().json();
        let rows = v["days"].as_array().unwrap();
        assert!(rows.len() < 61 && rows.len() >= 2, "{g}");
        let rev: i64 = rows.iter().map(|r| r["revenue"].as_i64().unwrap()).sum();
        assert_eq!(rev, 600, "{g}");
        assert_eq!(v["totals"]["sessions"], 2);
        assert_eq!(v["group"], g);
    }
    // Kỳ tuần bắt đầu thứ Hai.
    let w = get(&app, &s, a, &q("week")).await.json();
    let first = w["days"][1]["date"].as_str().unwrap().to_string();
    let n = app::services::opening_hours::parse_date(&first).unwrap();
    assert_eq!((n + 3).rem_euclid(7), 0);
    get(&app, &s, a, "?group=year").await.assert_unprocessable();
}

fn ymd(n: i64) -> String {
    let (y, m, d) = app::services::opening_hours::civil_from_days(n);
    format!("{y:04}-{m:02}-{d:02}")
}

async fn export(app: &Application, s: &TestResponse, id: i64, query: &str) -> TestResponse {
    app.get(format!("/branches/{id}/reports/revenue/export{query}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn xuat_csv_vao_bucket_rieng_tra_url_tam(app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("private")?;
    let (a, ta, ia) = branch("sora-a").await;
    let (b, _, _) = branch("sora-b").await;
    session(a, ta, ia, "e1", "closed", vn_ts(0, 10), &[(2, 200, "served")]).await;

    let (manager, s) = login_as(&app, "manager").await;
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({manager.id}, {a})")
        .insert()
        .await?;
    let r = export(&app, &s, a, "").await;
    r.assert_ok().assert_json_path("expires_in", 300);
    let j = r.json();
    assert!(j["filename"].as_str().unwrap().ends_with(".csv"));
    assert!(!j["url"].as_str().unwrap().is_empty());
    // File nằm ở đĩa riêng tư, đúng nội dung: dòng ngày hôm nay + dòng tổng.
    let files: Vec<String> = disk.files(&format!("exports/revenue/{a}")).try_collect().await?;
    assert_eq!(files.len(), 1, "{files:?}");
    let body = String::from_utf8(disk.get(&files[0]).await?.to_vec()).unwrap();
    assert!(
        body.starts_with("ngay,so_phien,so_mon,doanh_thu,trung_binh_phien\n"),
        "{body}"
    );
    assert!(body.contains(",1,2,200,200\n"), "{body}");
    assert!(body.ends_with("tong,1,2,200,200\n"), "{body}");

    // Quyền và validate giống API xem.
    export(&app, &s, b, "").await.assert_forbidden();
    export(&app, &s, a, "?from=abc").await.assert_unprocessable();
    let (_, staff) = login_as(&app, "staff").await;
    export(&app, &staff, a, "").await.assert_forbidden();
    app.get(format!("/branches/{a}/reports/revenue/export"))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn tong_hop_toan_chuoi_chi_owner(app: Application) {
    let (a, ta, ia) = branch("sora-a").await;
    let (b, tb, ib) = branch("sora-b").await;
    session(a, ta, ia, "a1", "closed", vn_ts(0, 10), &[(2, 200, "served")]).await;
    session(a, ta, ia, "a2", "open", vn_ts(0, 11), &[(1, 999, "served")]).await;
    session(b, tb, ib, "b1", "closed", vn_ts(0, 10), &[(1, 700, "served")]).await;

    let (_, s) = login_as(&app, "owner").await;
    app.get("/reports/revenue/chain")
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("branches.0.revenue", 200)
        .assert_json_path("branches.1.revenue", 700)
        .assert_json_path("totals.revenue", 900)
        .assert_json_path("totals.sessions", 2);
    app.get("/reports/revenue/chain?from=abc")
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable();

    let (manager, m) = login_as(&app, "manager").await;
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({manager.id}, {a})")
        .insert()
        .await
        .unwrap();
    app.get("/reports/revenue/chain")
        .with_cookies_from(&m)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
}

/// Chi nhánh trống (không bàn/món) — đủ cho đếm số câu lệnh SQL của `/reports/revenue/chain`.
async fn plain_branch(code: &str) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
}

/// T-02: số câu lệnh SQL của `/reports/revenue/chain` không được tăng theo số chi nhánh — đỏ nếu
/// code quay lại gọi `revenue_data()` trong vòng lặp theo từng chi nhánh (N+1).
#[laravel::test]
async fn khong_n_cong_1_khi_tang_so_chi_nhanh(app: Application) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    let count = Arc::new(AtomicI64::new(0));
    let counter = count.clone();
    db::listen(move |query| {
        // Chỉ đếm 2 câu lệnh riêng của `chain_revenue` (danh sách chi nhánh + doanh thu gộp một lần),
        // không đếm các câu lệnh của request khác (vd. đăng nhập) hay của `revenue_data()` (SQL khác).
        if query.sql.starts_with("SELECT id, code, name FROM branches")
            || query.sql.starts_with("SELECT ts.branch_id AS branch_id")
        {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });

    let (_, s) = login_as(&app, "owner").await;

    plain_branch("sora-n1").await;
    count.store(0, Ordering::SeqCst);
    app.get("/reports/revenue/chain")
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    let with_1 = count.load(Ordering::SeqCst);

    for i in 0..9 {
        plain_branch(&format!("sora-n{i}-extra")).await;
    }
    count.store(0, Ordering::SeqCst);
    app.get("/reports/revenue/chain")
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    let with_10 = count.load(Ordering::SeqCst);

    assert_eq!(
        with_1, 2,
        "1 chi nhánh: phải đúng 2 câu lệnh (danh sách + doanh thu gộp)"
    );
    assert_eq!(
        with_10, with_1,
        "10 chi nhánh vẫn phải cùng số câu lệnh như 1 chi nhánh (không N+1)"
    );
}
