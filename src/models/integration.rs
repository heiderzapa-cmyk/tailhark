use laravel::model::model;
use laravel::time::Timestamp;

/// A saved place to send alerts to, reusable by any alert rule.
#[model]
pub struct Integration {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    pub channel: String,
    pub webhook_url: Option<String>,
    pub email: Option<String>,
    #[default]
    pub is_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
