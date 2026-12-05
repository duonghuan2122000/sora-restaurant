use laravel::db;
use laravel::testing::prelude::*;

/// Test kết nối được MySQL thật qua `.refresh_database()` (N-06).
#[laravel::test]
async fn ket_noi_duoc_mysql_cho_test(_app: Application) -> laravel::Result<()> {
    let ket_qua = db::query!("SELECT 1").scalar::<i64>().await?;
    assert_eq!(ket_qua, Some(1));
    Ok(())
}
