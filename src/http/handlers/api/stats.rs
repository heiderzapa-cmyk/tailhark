use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::prelude::*;
use serde_json::json;

use super::{current_user, project_by_slug};
use crate::access::project_ids;
use crate::models::AlertTriggered;

const MAX_HOURS: i64 = 168;
const TOP_ERRORS: usize = 10;

#[laravel::query]
pub struct StatParams {
    project: Option<String>,
    hours: Option<i64>,
}

/// Volume by level and the most frequent errors in the window: the quickest read on a project's health.
pub async fn show(Query(params): Query<StatParams>) -> laravel::Result<Response> {
    let user = current_user().await?;

    let mut ids = project_ids(&user).await?;
    if let Some(slug) = params.project.as_deref() {
        match project_by_slug(&user, slug).await? {
            Ok(project) => ids = vec![project.id],
            Err(response) => return Ok(response),
        }
    }

    let hours = params.hours.unwrap_or(24).clamp(1, MAX_HOURS);
    let since = laravel::now().minus(hours.hours()).timestamp();
    let in_window =
        || db::table("log_entries").filter(col("project_id").is_in(ids.clone()) & col("occurred_at").ge(since));

    let by_level: Vec<(String, i64)> = in_window()
        .select(("level", col("*").count()))
        .group_by(["level"])
        .get()
        .await?;
    let by_level: HashMap<String, i64> = by_level.into_iter().collect();
    let count = |level: &str| by_level.get(level).copied().unwrap_or(0);

    let mut top: Vec<(String, i64)> = in_window()
        .filter(col("level").is_in(["error", "critical"]))
        .select(("message", col("*").count()))
        .group_by(["message"])
        .get()
        .await?;
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(TOP_ERRORS);

    let alerts = AlertTriggered::query()
        .filter(AlertTriggered::project_id.is_in(ids.clone()) & AlertTriggered::triggered_at.ge(since))
        .count()
        .await?;

    Ok(Json(json!({
        "hours": hours,
        "project": params.project,
        "logs": by_level.values().sum::<i64>(),
        "errors": count("error") + count("critical"),
        "by_level": {
            "info": count("info"),
            "warning": count("warning"),
            "error": count("error"),
            "critical": count("critical"),
        },
        "top_errors": top.into_iter().map(|(message, count)| json!({ "message": message, "count": count })).collect::<Vec<_>>(),
        "alerts_fired": alerts,
    }))
    .into_response())
}
