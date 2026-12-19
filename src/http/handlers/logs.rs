use laravel::context;
use laravel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::http::ingest::{IngestRequest, validate_batch};
use crate::jobs::IngestLogsJob;
use crate::models::{Project, User};
use crate::plans;

const MAX_BATCH_SIZE: usize = 500;

fn rejection(status: u16, error: &str, message: &str, details: impl serde::Serialize) -> Response {
    Json(json!({ "error": error, "message": message, "details": details }))
        .with_status(status)
        .into_response()
}

/// The whole batch is refused when it would take the account past its plan's daily events.
async fn over_quota(project_id: i64, incoming: usize) -> laravel::Result<Option<Response>> {
    let Some(project) = Project::find(project_id).await? else {
        return Ok(None);
    };
    let Some(owner) = User::find(project.user_id).await? else {
        return Ok(None);
    };

    let plan = plans::for_user(&owner);
    let used = plans::events_today(&owner).await?;
    if used + incoming as u64 <= plan.events_per_day {
        return Ok(None);
    }

    let message = format!(
        "Daily limit of {} events reached on the {} plan. It resets at midnight UTC.",
        plan.events_per_day, plan.name
    );

    Ok(Some(rejection(429, "quota_exceeded", &message, ())))
}

pub async fn store(request: Request) -> laravel::Result<Response> {
    let project_id: i64 = context::get_hidden("ingest_project_id").or_abort(401)?;

    let payload: IngestRequest = request.parse()?;

    if payload.events.is_empty() {
        return Ok(rejection(
            422,
            "validation_failed",
            "events must contain at least 1 item",
            (),
        ));
    }

    if payload.events.len() > MAX_BATCH_SIZE {
        return Ok(rejection(
            413,
            "payload_too_large",
            "Maximum batch size is 500 events",
            (),
        ));
    }

    let details = validate_batch(&payload.events);
    if !details.is_empty() {
        return Ok(rejection(
            422,
            "validation_failed",
            "One or more events failed validation",
            details,
        ));
    }

    if let Some(rejected) = over_quota(project_id, payload.events.len()).await? {
        return Ok(rejected);
    }

    let batch_id = request
        .header("X-Batch-Id")
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned);
    let accepted = payload.events.len();

    IngestLogsJob {
        project_id,
        batch_id: batch_id.clone(),
        events: payload.events,
    }
    .dispatch()
    .await?;

    Ok(
        Json(json!({ "status": "accepted", "batch_id": batch_id, "accepted": accepted }))
            .with_status(202)
            .into_response(),
    )
}
