use serde::{Deserialize, Serialize};
use serde_json::Value;

use laravel::time::Timestamp;

#[laravel::input]
pub struct IngestRequest {
    pub events: Vec<LogEventInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warning,
    Error,
    Critical,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
        }
    }
}

#[laravel::input]
#[derive(Serialize)]
pub struct LogEventInput {
    pub level: LogLevel,
    pub message: String,
    pub context: Option<Value>,
    pub occurred_at: Option<Timestamp>,
}

#[derive(Debug, Serialize)]
pub struct IngestAcceptedResponse {
    pub status: &'static str,
    pub batch_id: String,
    pub accepted: usize,
}

#[derive(Debug, Serialize)]
pub struct ValidationDetail {
    pub index: usize,
    pub field: &'static str,
    pub reason: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<ValidationDetail>>,
}

use sha2::{Digest, Sha256};

pub fn hash_api_key(raw_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_key.as_bytes());
    hex::encode(hasher.finalize())
}

/// The key a project's services use to send logs.
pub fn generate_api_key() -> String {
    format!("thi_{}", laravel::str::random(40))
}

/// A personal token for reading data through the API.
pub fn generate_api_token() -> String {
    format!("thp_{}", laravel::str::random(40))
}

pub fn extract_api_key<'a>(bearer: Option<&'a str>, alias_key: Option<&'a str>) -> Option<&'a str> {
    if let Some(auth) = bearer
        && let Some(token) = auth.strip_prefix("Bearer ")
    {
        let trimmed = token.trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    alias_key.map(str::trim).filter(|s| !s.is_empty())
}

pub fn validate_batch(events: &[LogEventInput]) -> Vec<ValidationDetail> {
    let mut errors = Vec::new();
    for (index, event) in events.iter().enumerate() {
        if event.message.trim().is_empty() {
            errors.push(ValidationDetail {
                index,
                field: "message",
                reason: "must not be empty",
            });
        } else if event.message.chars().count() > 4096 {
            errors.push(ValidationDetail {
                index,
                field: "message",
                reason: "exceeds 4096 characters",
            });
        }

        if let Some(ctx) = &event.context
            && let Ok(encoded) = serde_json::to_vec(ctx)
            && encoded.len() > 16 * 1024
        {
            errors.push(ValidationDetail {
                index,
                field: "context",
                reason: "exceeds 16 KB serialized",
            });
        }
    }
    errors
}
