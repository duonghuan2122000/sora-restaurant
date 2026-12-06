use laravel::model::model;
use laravel::time::Timestamp;

/// Lượt gọi món trong một phiên bàn. `source`: guest / staff. `status`: pending → confirmed.
#[model]
pub struct OrderBatch {
    pub id: i64,
    pub session_id: i64,
    pub idempotency_key: String,
    #[default]
    pub source: String,
    #[default]
    pub status: String,
    pub note: Option<String>,
    pub confirmed_by: Option<i64>,
    pub confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
