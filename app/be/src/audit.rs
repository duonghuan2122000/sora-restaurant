//! Hàm dùng chung ghi nhật ký thao tác nhạy cảm (sửa giá, hủy món, đóng bàn, duyệt món...).
use laravel::db;
use serde_json::Value;

/// Một dòng nhật ký. `action`/`entity` bắt buộc, còn lại tùy chọn.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    action: String,
    entity: String,
    user_id: Option<i64>,
    branch_id: Option<i64>,
    entity_id: Option<String>,
    before: Option<Value>,
    after: Option<Value>,
}

impl AuditEntry {
    pub fn new(action: impl Into<String>, entity: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            entity: entity.into(),
            user_id: None,
            branch_id: None,
            entity_id: None,
            before: None,
            after: None,
        }
    }

    pub fn user(mut self, user_id: i64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn branch(mut self, branch_id: i64) -> Self {
        self.branch_id = Some(branch_id);
        self
    }

    pub fn entity_id(mut self, entity_id: impl ToString) -> Self {
        self.entity_id = Some(entity_id.to_string());
        self
    }

    pub fn before(mut self, before: Value) -> Self {
        self.before = Some(before);
        self
    }

    pub fn after(mut self, after: Value) -> Self {
        self.after = Some(after);
        self
    }
}

/// Ghi một dòng nhật ký; thời điểm do cơ sở dữ liệu tự đặt.
pub async fn record(entry: AuditEntry) -> laravel::Result<()> {
    if entry.action.trim().is_empty() || entry.entity.trim().is_empty() {
        return Err(laravel::Error::msg("Nhật ký cần có action và entity"));
    }
    let AuditEntry {
        action,
        entity,
        user_id,
        branch_id,
        entity_id,
        before,
        after,
    } = entry;
    db::query!(
        "INSERT INTO audit_logs (branch_id, user_id, action, entity, entity_id, `before`, `after`) \
         VALUES ({branch_id}, {user_id}, {action}, {entity}, {entity_id}, {before}, {after})"
    )
    .insert()
    .await
    .map(|_| ())
}
