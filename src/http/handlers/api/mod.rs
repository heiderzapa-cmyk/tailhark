//! The read API (`/api/v1`), authenticated with a personal token and scoped to its owner.

pub mod account;
pub mod alerts;
pub mod logs;
pub mod projects;
pub mod stats;

use laravel::context;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Project, User};

pub fn error(status: u16, error: &str, message: &str) -> Response {
    Json(json!({ "error": error, "message": message }))
        .with_status(status)
        .into_response()
}

/// The token's owner, set by the `verify_api_token` middleware.
pub async fn current_user() -> laravel::Result<User> {
    let id: u64 = context::get_hidden("api_user_id").or_abort(401)?;

    User::find(id).await?.or_abort(401)
}

/// A project of `user` by slug, or the 404 response to return.
pub async fn project_by_slug(user: &User, slug: &str) -> laravel::Result<Result<Project, Response>> {
    let project = Project::first_where(Project::slug.eq(slug) & Project::user_id.eq(user.id)).await?;

    Ok(project.ok_or_else(|| error(404, "not_found", &format!("No project with slug \"{slug}\""))))
}
