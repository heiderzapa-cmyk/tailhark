use app::http::ingest::{LogEventInput, LogLevel, hash_api_key};
use app::jobs::IngestLogsJob;
use app::models::{LogEntry, Project, User};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

async fn project_with_key(key: &str) -> laravel::Result<Project> {
    let user = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: "acme",
        api_key_hash: hash_api_key(key),
        environment: "production",
    })
    .await
}

fn events() -> serde_json::Value {
    json!({ "events": [{ "level": "error", "message": "Boom", "context": { "user": 1 } }] })
}

#[laravel::test]
async fn ingesting_requires_a_valid_key(app: Application) {
    app.post("/api/ingest/logs").json(events()).await.assert_unauthorized();
}

#[laravel::test]
async fn a_valid_batch_is_accepted_and_queued(app: Application) -> laravel::Result<()> {
    project_with_key("secret").await?;
    let queue = queue::fake();

    app.post("/api/ingest/logs")
        .header("Authorization", "Bearer secret")
        .json(events())
        .await
        .assert_status(202);

    queue.assert_pushed_where::<IngestLogsJob>(|job| job.events.len() == 1);

    Ok(())
}

#[laravel::test]
async fn an_invalid_batch_is_rejected(app: Application) -> laravel::Result<()> {
    project_with_key("secret").await?;
    let queue = queue::fake();

    app.post("/api/ingest/logs")
        .header("X-Ingest-Key", "secret")
        .json(json!({ "events": [{ "level": "info", "message": "  " }] }))
        .await
        .assert_status(422);

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn the_job_stores_log_entries(app: Application) -> laravel::Result<()> {
    let project = project_with_key("secret").await?;

    app.job(IngestLogsJob {
        project_id: project.id,
        batch_id: "batch-1".into(),
        events: vec![LogEventInput {
            level: LogLevel::Critical,
            message: "Down".into(),
            context: None,
            occurred_at: "2026-10-05T19:30:00Z".parse().ok(),
        }],
    })
    .await
    .assert_succeeded();

    assert_eq!(LogEntry::query().count().await?, 1);

    Ok(())
}
