use app::events::{AlertFired, LogsIngested};
use app::http::ingest::{LogEventInput, LogLevel};
use app::jobs::{EvaluateAlertRules, IngestLogsJob};
use app::mail::AlertFiredMail;
use app::models::{AlertRule, AlertTriggered, Project, User};
use laravel::broadcast;
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn project_with_rule(threshold: i64) -> laravel::Result<Project> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: "acme",
        api_key_hash: "hash",
        environment: "production",
    })
    .await?;

    create!(AlertRule {
        project_id: project.id,
        name: "Too many errors",
        level: "error",
        threshold_count: threshold,
        window_minutes: 5,
        webhook_url: "https://hooks.example.com/alert",
    })
    .await?;

    Ok(project)
}

fn error_event() -> LogEventInput {
    LogEventInput {
        level: LogLevel::Error,
        message: "Boom".into(),
        context: None,
        occurred_at: None,
    }
}

async fn ingest(app: &Application, project: &Project, count: usize) {
    app.job(IngestLogsJob {
        project_id: project.id,
        batch_id: "batch".into(),
        events: (0..count).map(|_| error_event()).collect(),
    })
    .await
    .assert_succeeded();
}

#[laravel::test]
async fn reaching_the_threshold_calls_the_webhook(app: Application) -> laravel::Result<()> {
    let project = project_with_rule(3).await?;
    let http = client::fake();

    ingest(&app, &project, 3).await;

    http.assert_sent_count(1);
    let alert = AlertTriggered::query().first().await?.expect("an alert");
    assert_eq!(alert.triggered_count, 3);
    assert_eq!(alert.status, "sent");

    Ok(())
}

#[laravel::test]
async fn staying_under_the_threshold_does_not_alert(app: Application) -> laravel::Result<()> {
    let project = project_with_rule(3).await?;
    let http = client::fake();

    ingest(&app, &project, 2).await;

    http.assert_nothing_sent();
    assert_eq!(AlertTriggered::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_rule_fires_once_per_window(app: Application) -> laravel::Result<()> {
    let project = project_with_rule(1).await?;
    let http = client::fake();

    ingest(&app, &project, 2).await;
    app.job(EvaluateAlertRules { project_id: project.id })
        .await
        .assert_succeeded();

    http.assert_sent_count(1);
    assert_eq!(AlertTriggered::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn ingesting_and_alerting_broadcast_to_the_monitor(app: Application) -> laravel::Result<()> {
    let project = project_with_rule(2).await?;
    let _http = client::fake();
    let broadcasts = broadcast::fake();

    ingest(&app, &project, 2).await;

    broadcasts.assert_broadcasted_where::<LogsIngested>(|event| {
        event.channels == [format!("private-monitor.{}", project.user_id)]
            && event.payload["count"] == 2
            && event.payload["has_errors"] == true
    });
    broadcasts.assert_broadcasted_times::<AlertFired>(1);

    Ok(())
}

async fn project_with_channel(channel: &str, webhook: Option<&str>, email: Option<&str>) -> laravel::Result<Project> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: "acme",
        api_key_hash: "hash",
        environment: "production",
    })
    .await?;

    create!(AlertRule {
        project_id: project.id,
        name: "Too many errors",
        level: "error",
        threshold_count: 1,
        window_minutes: 5,
        channel: channel,
        webhook_url: webhook,
        email: email,
    })
    .await?;

    Ok(project)
}

#[laravel::test]
async fn slack_rules_post_a_text_message(app: Application) -> laravel::Result<()> {
    let project = project_with_channel("slack", Some("https://hooks.slack.com/services/T/B/x"), None).await?;
    let http = client::fake();

    ingest(&app, &project, 1).await;

    http.assert_sent(|request| {
        request.url().starts_with("https://hooks.slack.com/")
            && request.data()["text"]
                .as_str()
                .is_some_and(|text| text.contains("Too many errors"))
    });
    assert_eq!(AlertTriggered::query().first().await?.expect("an alert").status, "sent");

    Ok(())
}

#[laravel::test]
async fn email_rules_send_a_message_and_no_webhook(app: Application) -> laravel::Result<()> {
    let project = project_with_channel("email", None, Some("ops@example.com")).await?;
    let http = client::fake();
    let mail = mail::fake();

    ingest(&app, &project, 1).await;

    http.assert_nothing_sent();
    mail.assert_sent_to::<AlertFiredMail>("ops@example.com");
    assert_eq!(AlertTriggered::query().first().await?.expect("an alert").status, "sent");

    Ok(())
}
