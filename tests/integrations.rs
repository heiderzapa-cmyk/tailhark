use app::alerts::CHANNELS;
use app::http::ingest::{LogEventInput, LogLevel};
use app::jobs::IngestLogsJob;
use app::mail::AlertFiredMail;
use app::models::{AlertRule, AlertTriggered, Integration, Project, User};
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const SLACK_URL: &str = "https://hooks.slack.com/services/T/B/x";

async fn integration(
    user: &User,
    channel: &str,
    webhook: Option<&str>,
    email: Option<&str>,
) -> laravel::Result<Integration> {
    create!(Integration {
        user_id: user.id,
        name: "Ops",
        channel: channel,
        webhook_url: webhook,
        email: email,
    })
    .await
}

async fn project(user: &User) -> laravel::Result<Project> {
    create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: "acme",
        api_key_hash: "hash",
        environment: "production",
    })
    .await
}

#[laravel::test]
async fn guests_cannot_see_integrations(app: Application) {
    app.get("/integrations").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_index_lists_integrations_with_their_rule_counts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let slack = integration(&user, "slack", Some(SLACK_URL), None).await?;
    let project = project(&user).await?;
    create!(AlertRule {
        project_id: project.id,
        name: "Errors",
        level: "error",
        threshold_count: 1,
        window_minutes: 5,
        integration_id: slack.id,
    })
    .await?;

    app.get("/integrations")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Integrations/Index")
        .equals("integrations.0.rules_count", 1);

    Ok(())
}

#[laravel::test]
async fn integrations_can_be_created_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;

    app.post("/integrations")
        .acting_as(&user)
        .form(json!({ "name": "Team Slack", "channel": "slack", "webhook_url": SLACK_URL, "is_enabled": "1" }))
        .await
        .assert_redirect_to("/integrations");
    let created = Integration::query().first().await?.expect("an integration");
    assert_eq!(created.channel, "slack");
    assert!(created.is_enabled);

    let url = format!("/integrations/{}", created.id);
    app.put(&url)
        .acting_as(&user)
        .form(json!({ "name": "On-call", "channel": "email", "email": "oncall@example.com" }))
        .await
        .assert_redirect_to("/integrations");
    let updated = Integration::find_or_fail(created.id).await?;
    assert_eq!(updated.name, "On-call");
    assert_eq!(updated.email.as_deref(), Some("oncall@example.com"));
    assert!(!updated.is_enabled);

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");
    assert_eq!(Integration::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn invalid_integrations_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;

    for payload in [
        json!({ "name": "", "channel": "slack", "webhook_url": SLACK_URL }),
        json!({ "name": "x", "channel": "sms", "webhook_url": SLACK_URL }),
        json!({ "name": "x", "channel": "slack", "webhook_url": "https://example.com/hook" }),
        json!({ "name": "x", "channel": "webhook", "webhook_url": "not a url" }),
        json!({ "name": "x", "channel": "email" }),
        json!({ "name": "x", "channel": "email", "email": "nope" }),
    ] {
        app.post("/integrations")
            .acting_as(&user)
            .form(payload)
            .await
            .assert_redirect();
    }

    assert_eq!(Integration::query().count().await?, 0);
    assert_eq!(CHANNELS.len(), 3);

    Ok(())
}

#[laravel::test]
async fn an_integration_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let slack = integration(&user, "slack", Some(SLACK_URL), None).await?;
    let project = project(&user).await?;
    create!(AlertRule {
        project_id: project.id,
        name: "Errors",
        level: "error",
        threshold_count: 1,
        window_minutes: 5,
        integration_id: slack.id,
    })
    .await?;

    app.delete(format!("/integrations/{}", slack.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    assert_eq!(Integration::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_test_button_sends_a_sample_alert(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let slack = integration(&user, "slack", Some(SLACK_URL), None).await?;
    let email = integration(&user, "email", None, Some("ops@example.com")).await?;
    let http = client::fake();
    let mail = mail::fake();

    app.post(format!("/integrations/{}/test", slack.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.post(format!("/integrations/{}/test", email.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    http.assert_sent_count(1);
    mail.assert_sent_to::<AlertFiredMail>("ops@example.com");
    assert_eq!(AlertTriggered::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_rule_alerts_through_its_integration(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let slack = integration(&user, "slack", Some(SLACK_URL), None).await?;
    let project = project(&user).await?;
    let http = client::fake();
    let _broadcasts = laravel::broadcast::fake();

    app.post(format!("/projects/{}/alert-rules", project.id))
        .acting_as(&user)
        .form(json!({
            "name": "Errors", "level": "error", "threshold_count": 1, "window_minutes": 5,
            "integration_id": slack.id, "is_enabled": "1"
        }))
        .await
        .assert_redirect();
    assert_eq!(
        AlertRule::query().first().await?.expect("a rule").integration_id,
        Some(slack.id)
    );

    let job = || IngestLogsJob {
        project_id: project.id,
        batch_id: "b".into(),
        events: vec![LogEventInput {
            level: LogLevel::Error,
            message: "Boom".into(),
            context: None,
            occurred_at: None,
        }],
    };
    app.job(job()).await.assert_succeeded();
    http.assert_sent(|request| request.url() == SLACK_URL);

    // A paused integration silences the rule.
    app.put(format!("/integrations/{}", slack.id))
        .acting_as(&user)
        .form(json!({ "name": "Ops", "channel": "slack", "webhook_url": SLACK_URL }))
        .await
        .assert_redirect();
    app.job(job()).await.assert_succeeded();
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn a_rule_cannot_point_to_a_missing_integration(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;

    app.post(format!("/projects/{}/alert-rules", project.id))
        .acting_as(&user)
        .form(json!({ "name": "Errors", "level": "error", "threshold_count": 1, "window_minutes": 5, "integration_id": 999 }))
        .await
        .assert_redirect();

    assert_eq!(AlertRule::query().count().await?, 0);

    Ok(())
}
