use laravel::db::{self, seeder};

/// Thương hiệu (1 bản ghi) và 2 chi nhánh mẫu. Bỏ qua bản ghi đã có (không ghi đè chỉnh sửa).
#[seeder]
pub async fn branches() -> laravel::Result<()> {
    let brand = db::query!("SELECT id FROM brand_settings LIMIT 1").select_one().await?;
    if brand.is_none() {
        db::query!("INSERT INTO brand_settings (name) VALUES ('Sora')")
            .insert()
            .await?;
    }

    for (code, name, address) in [
        ("sora-q1", "Sora Quận 1", "1 Lê Lợi, Quận 1, TP.HCM"),
        ("sora-q3", "Sora Quận 3", "3 Võ Văn Tần, Quận 3, TP.HCM"),
    ] {
        let exists = db::query!("SELECT id FROM branches WHERE code = {code}")
            .select_one()
            .await?;
        if exists.is_none() {
            db::query!(
                "INSERT INTO branches (code, name, address, auto_confirm) VALUES ({code}, {name}, {address}, false)"
            )
            .insert()
            .await?;
        }
    }

    Ok(())
}
