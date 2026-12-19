use laravel::prelude::*;
use serde_json::json;

use super::current_user;
use crate::access::project_ids;
use crate::http::handlers::dashboard::counts_by_project;
use crate::models::Project;

pub async fn index() -> laravel::Result<Response> {
    let user = current_user().await?;
    let since = laravel::now().minus(24.hours()).timestamp();
    let ids = project_ids(&user).await?;
    let logs = counts_by_project(since, None, &ids).await?;
    let errors = counts_by_project(since, Some(&["error", "critical"]), &ids).await?;

    let projects: Vec<_> = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|project| {
            json!({
                "name": project.name,
                "slug": project.slug,
                "environment": project.environment,
                "is_active": project.is_active,
                "logs_24h": logs.get(&project.id).copied().unwrap_or(0),
                "errors_24h": errors.get(&project.id).copied().unwrap_or(0),
            })
        })
        .collect();

    Ok(Json(json!({ "data": projects })).into_response())
}
