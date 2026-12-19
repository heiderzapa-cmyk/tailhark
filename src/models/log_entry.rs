use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct LogEntry {
    pub id: i64,
    pub project_id: i64,
    pub level: String,
    pub message: String,
    pub context: Option<Value>,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
