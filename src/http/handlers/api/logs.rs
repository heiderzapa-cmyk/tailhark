use laravel::prelude::*;
use serde_json::json;

use super::{current_user, error, project_by_slug};
use crate::access::project_ids;
use crate::models::{LogEntry, Project};

const LEVELS: [&str; 4] = ["info", "warning", "error", "critical"];
const MAX_LIMIT: u64 = 100;
const MAX_MINUTES: i64 = 7 * 24 * 60;

#[laravel::query]
pub struct LogParams {
    project: Option<String>,
    level: Option<String>,
    q: Option<String>,
    minutes: Option<i64>,
    limit: Option<u64>,
}

/// Newest first. `level` can be one level or a comma list; `minutes` limits how far back to look.
pub async fn index(Query(params): Query<LogParams>) -> laravel::Result<Response> {
    let user = current_user().await?;

    let mut ids = project_ids(&user).await?;
    if let Some(slug) = params.project.as_deref() {
        match project_by_slug(&user, slug).await? {
            Ok(project) => ids = vec![project.id],
            Err(response) => return Ok(response),
        }
    }

    let levels: Vec<&str> = params
        .level
        .as_deref()
        .map(|level| level.split(',').map(str::trim).collect())
        .unwrap_or_default();
    if let Some(bad) = levels.iter().find(|level| !LEVELS.contains(level)) {
        return Ok(error(
            422,
            "invalid_level",
            &format!("Unknown level \"{bad}\". Use info, warning, error or critical."),
        ));
    }

    let mut query = LogEntry::query().filter(LogEntry::project_id.is_in(ids));
    if !levels.is_empty() {
        query = query.filter(LogEntry::level.is_in(levels));
    }
    if let Some(term) = params.q.as_deref().filter(|term| !term.is_empty()) {
        query = query.filter(LogEntry::message.like(format!("%{term}%")));
    }
    if let Some(minutes) = params.minutes {
        let minutes = minutes.clamp(1, MAX_MINUTES);
        query = query.filter(LogEntry::occurred_at.ge(laravel::now().minus(minutes.minutes()).timestamp()));
    }

    let entries = query
        .order_by(LogEntry::occurred_at.desc())
        .limit(params.limit.unwrap_or(50).clamp(1, MAX_LIMIT))
        .get()
        .await?;

    let slugs: std::collections::HashMap<i64, String> = Project::query()
        .filter(Project::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|project| (project.id, project.slug))
        .collect();

    let data: Vec<_> = entries
        .into_iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "project": slugs.get(&entry.project_id),
                "level": entry.level,
                "message": entry.message,
                "context": entry.context,
                "occurred_at": entry.occurred_at,
            })
        })
        .collect();

    Ok(Json(json!({ "data": data })).into_response())
}
