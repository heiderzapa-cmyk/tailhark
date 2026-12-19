use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Project {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    pub slug: String,
    #[serde(skip)]
    pub api_key_hash: String,
    pub environment: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
