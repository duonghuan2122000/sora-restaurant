use laravel::model::model;
use laravel::time::Timestamp;

/// Món trong một lượt gọi. Tên, giá, tùy chọn là snapshot lúc gọi; mỗi mốc thời gian là lần đầu đạt trạng thái đó.
/// `status`: pending / cooking / ready / served / cancelled.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub batch_id: i64,
    pub item_id: i64,
    pub item_name_snapshot: String,
    pub unit_price_snapshot: i64,
    #[default]
    pub qty: i32,
    pub options_snapshot: Option<serde_json::Value>,
    pub note: Option<String>,
    pub line_total: i64,
    #[default]
    pub status: String,
    pub cancel_reason: Option<String>,
    pub cancelled_by: Option<i64>,
    pub confirmed_at: Option<Timestamp>,
    pub cooking_at: Option<Timestamp>,
    pub ready_at: Option<Timestamp>,
    pub served_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
