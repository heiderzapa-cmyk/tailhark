use app::http::ingest::hash_api_key;
use app::models::{Integration, LogEntry, Project, User};
use app::plans::{self, PLANS};
use laravel::db;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

async fn project_of(user: &User, slug: &str) -> laravel::Result<Project> {
    create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: slug,
        api_key_hash: hash_api_key("secret"),
        environment: "production",
    })
    .await
}

fn payload(slug: &str) -> serde_json::Value {
    json!({ "name": "Acme", "slug": slug, "environment": "staging" })
}

#[test]
fn plans_grow_with_their_price() {
    for pair in PLANS.windows(2) {
        assert!(pair[0].price_usd < pair[1].price_usd);
        assert!(pair[0].events_per_day < pair[1].events_per_day);
        assert!(pair[0].retention_days < pair[1].retention_days);
    }
    assert!(plans::find("nope").is_none());
}

#[laravel::test]
async fn the_free_plan_allows_a_single_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form(payload("first"))
        .await
        .assert_redirect();
    app.post("/projects")
        .acting_as(&user)
        .form(payload("second"))
        .await
        .assert_redirect();

    assert_eq!(Project::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_pro_plan_allows_more_projects(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;

    for slug in ["a", "b", "c"] {
        app.post("/projects")
            .acting_as(&user)
            .form(payload(slug))
            .await
            .assert_redirect();
    }

    assert_eq!(Project::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn the_free_plan_only_includes_email_alerts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/integrations")
        .acting_as(&user)
        .form(json!({ "name": "Ops", "channel": "slack", "webhook_url": "https://hooks.slack.com/services/T/B/x" }))
        .await
        .assert_redirect();
    assert_eq!(Integration::query().count().await?, 0);

    app.post("/integrations")
        .acting_as(&user)
        .form(json!({ "name": "Ops", "channel": "email", "email": "ops@example.com" }))
        .await
        .assert_redirect_to("/integrations");
    assert_eq!(Integration::query().count().await?, 1);

    Ok(())
}

async fn fill_today(project: &Project, rows: u64) -> laravel::Result<()> {
    let (id, rows) = (project.id, rows as i64);

    db::query!(
        "INSERT INTO log_entries (project_id, level, message, occurred_at, created_at, updated_at) \
         SELECT {id}, 'info', 'filler', NOW(), NOW(), NOW() FROM generate_series(1, {rows})"
    )
    .statement()
    .await?;

    Ok(())
}

#[laravel::test]
async fn ingesting_past_the_daily_limit_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project_of(&user, "acme").await?;
    let limit = plans::for_user(&user).events_per_day;
    let queue = queue::fake();

    fill_today(&project, limit - 1).await?;

    app.post("/api/ingest/logs")
        .header("X-Ingest-Key", "secret")
        .json(json!({ "events": [{ "level": "info", "message": "last one" }] }))
        .await
        .assert_status(202);

    fill_today(&project, 1).await?;

    app.post("/api/ingest/logs")
        .header("X-Ingest-Key", "secret")
        .json(json!({ "events": [{ "level": "info", "message": "one too many" }] }))
        .await
        .assert_status(429)
        .assert_json_path("error", "quota_exceeded");

    queue.assert_pushed_times::<app::jobs::IngestLogsJob>(1);

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_only_what_the_plan_no_longer_keeps(app: Application) -> laravel::Result<()> {
    let free = User::factory().create().await?;
    let pro = create!(User::factory() { plan: "pro" }).await?;
    let old = laravel::now().minus(10.days()).timestamp();

    for (user, slug) in [(&free, "free-project"), (&pro, "pro-project")] {
        let project = project_of(user, slug).await?;
        create!(LogEntry {
            project_id: project.id,
            level: "info",
            message: "old",
            occurred_at: old,
        })
        .await?;
    }

    app.command("logs:prune").await.assert_successful();

    // Free keeps 3 days, Pro keeps 30.
    assert_eq!(LogEntry::query().count().await?, 1);

    Ok(())
}
