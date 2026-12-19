use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AlertRule {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub level: String,
    pub threshold_count: i64,
    pub window_minutes: i64,
    pub integration_id: Option<i64>,
    #[default]
    pub channel: String,
    pub webhook_url: Option<String>,
    pub email: Option<String>,
    #[default]
    pub is_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "alerts_triggered")]
pub struct AlertTriggered {
    pub id: i64,
    pub alert_rule_id: i64,
    pub project_id: i64,
    pub triggered_count: i64,
    pub status: String,
    pub triggered_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
