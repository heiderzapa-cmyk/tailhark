use laravel::context;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::http::ingest::{extract_api_key, hash_api_key};
use crate::models::Project;

fn rejection(status: u16, error: &str, message: &str) -> Response {
    Json(json!({ "error": error, "message": message }))
        .with_status(status)
        .into_response()
}

#[middleware]
pub async fn verify_ingest_key(request: Request, next: Next) -> laravel::Result<Response> {
    let bearer = request.header("Authorization");
    let alias_key = request.header("X-Ingest-Key");

    let Some(raw_key) = extract_api_key(bearer, alias_key) else {
        return Ok(rejection(401, "unauthorized", "Invalid or missing API key"));
    };

    let project = Project::first_where(Project::api_key_hash.eq(hash_api_key(raw_key))).await?;

    let Some(project) = project else {
        return Ok(rejection(401, "unauthorized", "Invalid or missing API key"));
    };

    if !project.is_active {
        return Ok(rejection(403, "project_inactive", "Project ingestion is disabled"));
    }

    context::add_hidden("ingest_project_id", project.id);

    Ok(next.run(request).await)
}
