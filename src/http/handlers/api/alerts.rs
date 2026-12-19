use std::collections::HashMap;

use laravel::prelude::*;
use serde_json::json;

use super::{current_user, project_by_slug};
use crate::access::project_ids;
use crate::models::{AlertRule, AlertTriggered, Project};

const MAX_LIMIT: u64 = 100;

#[laravel::query]
pub struct AlertParams {
    project: Option<String>,
    limit: Option<u64>,
}

/// The alerts that fired most recently, newest first.
pub async fn index(Query(params): Query<AlertParams>) -> laravel::Result<Response> {
    let user = current_user().await?;

    let mut ids = project_ids(&user).await?;
    if let Some(slug) = params.project.as_deref() {
        match project_by_slug(&user, slug).await? {
            Ok(project) => ids = vec![project.id],
            Err(response) => return Ok(response),
        }
    }

    let fired = AlertTriggered::query()
        .filter(AlertTriggered::project_id.is_in(ids.clone()))
        .order_by(AlertTriggered::triggered_at.desc())
        .limit(params.limit.unwrap_or(20).clamp(1, MAX_LIMIT))
        .get()
        .await?;

    let rules: HashMap<i64, String> = AlertRule::query()
        .filter(AlertRule::project_id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|rule| (rule.id, rule.name))
        .collect();
    let slugs: HashMap<i64, String> = Project::query()
        .filter(Project::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|project| (project.id, project.slug))
        .collect();

    let data: Vec<_> = fired
        .into_iter()
        .map(|alert| {
            json!({
                "rule": rules.get(&alert.alert_rule_id),
                "project": slugs.get(&alert.project_id),
                "count": alert.triggered_count,
                "status": alert.status,
                "triggered_at": alert.triggered_at,
            })
        })
        .collect();

    Ok(Json(json!({ "data": data })).into_response())
}
