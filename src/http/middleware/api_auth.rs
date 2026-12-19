use laravel::context;
use laravel::http::{Next, Request, Response, middleware};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::ingest::{extract_api_key, hash_api_key};
use crate::models::ApiToken;

/// Seconds between `last_used_at` writes, so a busy client does not turn every read into a write.
const TOUCH_EVERY: i64 = 300;

fn unauthorized() -> Response {
    Json(json!({ "error": "unauthorized", "message": "Invalid or missing API token" }))
        .with_status(401)
        .into_response()
}

#[middleware]
pub async fn verify_api_token(request: Request, next: Next) -> laravel::Result<Response> {
    let Some(raw_token) = extract_api_key(request.header("Authorization"), None) else {
        return Ok(unauthorized());
    };

    let Some(mut token) = ApiToken::first_where(ApiToken::token_hash.eq(hash_api_key(raw_token))).await? else {
        return Ok(unauthorized());
    };

    let now = laravel::now().timestamp();
    let stale = token
        .last_used_at
        .is_none_or(|used| now.as_second() - used.as_second() > TOUCH_EVERY);
    if stale {
        update!(token { last_used_at: now }).await?;
    }

    context::add_hidden("api_user_id", token.user_id);

    Ok(next.run(request).await)
}
