use laravel::prelude::*;
use serde_json::json;

use super::current_user;
use crate::plans;

/// The token's owner with their plan and today's usage.
pub async fn show() -> laravel::Result<Response> {
    let user = current_user().await?;
    let plan = plans::for_user(&user);
    let usage = plans::usage(&user).await?;

    Ok(Json(json!({
        "name": user.name,
        "email": user.email,
        "plan": plan,
        "usage": { "projects": usage.projects, "events_today": usage.events_today },
    }))
    .into_response())
}
