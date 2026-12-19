use laravel::model::model;
use laravel::time::Timestamp;

/// A personal token for the read API. Only its hash is stored, so it is shown once at creation.
#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
