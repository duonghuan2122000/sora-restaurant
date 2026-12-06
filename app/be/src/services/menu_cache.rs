//! Menu khách cache theo chi nhánh (E-11). Khóa chứa số phiên bản chung `menu:version`;
//! đổi menu chung hoặc ghi đè → `bump()` → mọi khóa cũ bị bỏ (hết hạn dần sau TTL).
//! shortcut: bump xóa cache mọi chi nhánh (kể cả khi chỉ đổi ghi đè một chi nhánh), tách theo chi nhánh khi tải menu lớn.
use laravel::cache;
use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::effective_menu::{self, EffectiveItem};

const VERSION_KEY: &str = "menu:version";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuCategory {
    pub id: i64,
    pub name: String,
    pub items: Vec<EffectiveItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerMenu {
    pub categories: Vec<MenuCategory>,
}

/// Xóa cache menu khách của mọi chi nhánh.
pub async fn bump() -> laravel::Result<()> {
    cache::increment_or_add(VERSION_KEY, 1, 365.days()).await?;
    Ok(())
}

async fn build(branch_id: i64) -> laravel::Result<CustomerMenu> {
    let items = effective_menu::for_branch(branch_id).await?;
    let rows = db::query!("SELECT id, name FROM categories WHERE deleted_at IS NULL")
        .select()
        .await?;
    let mut names = std::collections::HashMap::new();
    for r in &rows {
        names.insert(r.try_get::<i64>("id")?, r.try_get::<String>("name")?);
    }
    // `items` đã theo thứ tự danh mục; gom các món liền nhau cùng danh mục.
    let mut categories: Vec<MenuCategory> = Vec::new();
    for item in items {
        match categories.last_mut() {
            Some(c) if c.id == item.category_id => c.items.push(item),
            _ => categories.push(MenuCategory {
                id: item.category_id,
                name: names.get(&item.category_id).cloned().unwrap_or_default(),
                items: vec![item],
            }),
        }
    }
    Ok(CustomerMenu { categories })
}

pub async fn for_branch(branch_id: i64) -> laravel::Result<CustomerMenu> {
    let version: i64 = cache::get(VERSION_KEY).await?.unwrap_or(0);
    let key = format!("menu:{version}:{branch_id}");
    cache::remember(&key, 1.hour(), async || build(branch_id).await).await
}
