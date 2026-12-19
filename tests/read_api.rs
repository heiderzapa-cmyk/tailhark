use app::http::ingest::hash_api_key;
use app::models::{AlertRule, AlertTriggered, ApiToken, LogEntry, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn account(name: &str, token: &str) -> laravel::Result<(User, Project)> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = create!(Project {
        user_id: user.id,
        name: name,
        slug: name,
        api_key_hash: hash_api_key(name),
        environment: "production",
    })
    .await?;
    create!(ApiToken {
        user_id: user.id,
        name: "test",
        token_hash: hash_api_key(token),
    })
    .await?;

    Ok((user, project))
}

async fn log(project: &Project, level: &str, message: &str) -> laravel::Result<()> {
    create!(LogEntry {
        project_id: project.id,
        level: level,
        message: message,
        occurred_at: laravel::now().timestamp(),
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn the_api_requires_a_valid_token(app: Application) -> laravel::Result<()> {
    account("ana", "thp_ana").await?;

    app.get("/api/v1/projects").await.assert_status(401);
    app.get("/api/v1/projects")
        .header("Authorization", "Bearer nope")
        .await
        .assert_status(401);
    app.get("/api/v1/projects")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn a_project_ingest_key_is_not_an_api_token(app: Application) -> laravel::Result<()> {
    account("ana", "thp_ana").await?;

    app.get("/api/v1/projects")
        .header("Authorization", "Bearer ana")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn each_token_only_sees_its_owners_data(app: Application) -> laravel::Result<()> {
    let (_, ana) = account("ana", "thp_ana").await?;
    let (_, ben) = account("ben", "thp_ben").await?;
    log(&ana, "error", "ana broke").await?;
    log(&ben, "error", "ben broke").await?;

    app.get("/api/v1/projects")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "ana")
        .assert_json_path("data.0.errors_24h", 1);

    app.get("/api/v1/logs")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.message", "ana broke");

    app.get("/api/v1/logs?project=ben")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_status(404);
    app.get("/api/v1/stats?project=ben")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn logs_can_be_filtered(app: Application) -> laravel::Result<()> {
    let (_, ana) = account("ana", "thp_ana").await?;
    log(&ana, "info", "started").await?;
    log(&ana, "warning", "slow query").await?;
    log(&ana, "error", "timeout on /pay").await?;
    log(&ana, "critical", "db down").await?;

    let get = |path: &'static str| app.get(path).header("Authorization", "Bearer thp_ana");

    get("/api/v1/logs?level=error,critical")
        .await
        .assert_json_count_at("data", 2);
    get("/api/v1/logs?q=timeout").await.assert_json_count_at("data", 1);
    get("/api/v1/logs?limit=2").await.assert_json_count_at("data", 2);
    get("/api/v1/logs?project=ana&minutes=60")
        .await
        .assert_json_count_at("data", 4);
    get("/api/v1/logs?level=loud")
        .await
        .assert_status(422)
        .assert_json_path("error", "invalid_level");

    Ok(())
}

#[laravel::test]
async fn stats_summarise_volume_and_top_errors(app: Application) -> laravel::Result<()> {
    let (_, ana) = account("ana", "thp_ana").await?;
    log(&ana, "info", "ok").await?;
    for _ in 0..3 {
        log(&ana, "error", "timeout on /pay").await?;
    }
    log(&ana, "critical", "db down").await?;

    let rule = create!(AlertRule {
        project_id: ana.id,
        name: "Errors",
        level: "error",
        threshold_count: 1,
        window_minutes: 5,
        webhook_url: "https://example.com/hook",
    })
    .await?;
    create!(AlertTriggered {
        alert_rule_id: rule.id,
        project_id: ana.id,
        triggered_count: 3,
        status: "sent",
        triggered_at: laravel::now().timestamp(),
    })
    .await?;

    app.get("/api/v1/stats?project=ana")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_json_path("logs", 5)
        .assert_json_path("errors", 4)
        .assert_json_path("by_level.error", 3)
        .assert_json_path("top_errors.0.message", "timeout on /pay")
        .assert_json_path("top_errors.0.count", 3)
        .assert_json_path("alerts_fired", 1);

    app.get("/api/v1/alerts")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_json_path("data.0.rule", "Errors")
        .assert_json_path("data.0.project", "ana");

    app.get("/api/v1/account")
        .header("Authorization", "Bearer thp_ana")
        .await
        .assert_json_path("plan.key", "pro")
        .assert_json_path("usage.projects", 1);

    Ok(())
}

#[laravel::test]
async fn a_token_is_created_once_and_can_be_revoked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/tokens")
        .acting_as(&user)
        .form(json!({ "name": "Claude" }))
        .await
        .assert_redirect_to("/settings/tokens");

    let stored = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("a token");
    assert_eq!(stored.token_hash.len(), 64);

    app.get("/settings/tokens")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Settings/Tokens")
        .has_count("tokens", 1)
        .missing("tokens.0.token_hash");

    let stranger = User::factory().create().await?;
    app.delete(format!("/settings/tokens/{}", stored.id))
        .acting_as(&stranger)
        .await
        .assert_status(404);

    app.delete(format!("/settings/tokens/{}", stored.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/tokens");
    assert_eq!(ApiToken::query().count().await?, 0);

    Ok(())
}
