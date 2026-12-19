use app::models::{AlertRule, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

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

async fn rule_for(project: &Project) -> laravel::Result<AlertRule> {
    create!(AlertRule {
        project_id: project.id,
        name: "Errors",
        level: "error",
        threshold_count: 5,
        window_minutes: 10,
        webhook_url: "https://hooks.example.com/a",
    })
    .await
}

fn payload() -> serde_json::Value {
    json!({
        "name": "Too many errors",
        "level": "critical",
        "threshold_count": 3,
        "window_minutes": 15,
        "webhook_url": "https://hooks.example.com/alert",
        "is_enabled": "1"
    })
}

#[laravel::test]
async fn guests_cannot_manage_rules(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;

    app.post(format!("/projects/{}/alert-rules", project.id))
        .form(payload())
        .await
        .assert_redirect_to("/login");

    assert_eq!(AlertRule::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_rule_can_be_created(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;

    app.post(format!("/projects/{}/alert-rules", project.id))
        .acting_as(&user)
        .form(payload())
        .await
        .assert_redirect();

    let rules = AlertRule::query().get().await?;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].project_id, project.id);
    assert!(rules[0].is_enabled);

    Ok(())
}

#[laravel::test]
async fn invalid_rules_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;

    app.post(format!("/projects/{}/alert-rules", project.id))
        .acting_as(&user)
        .form(json!({ "name": "x", "level": "nope", "threshold_count": 0, "window_minutes": 5, "webhook_url": "not a url" }))
        .await
        .assert_redirect();

    assert_eq!(AlertRule::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_rule_can_be_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;
    let rule = rule_for(&project).await?;
    let url = format!("/projects/{}/alert-rules/{}", project.id, rule.id);

    app.put(&url).acting_as(&user).form(payload()).await.assert_redirect();
    assert_eq!(AlertRule::find_or_fail(rule.id).await?.threshold_count, 3);

    app.delete(&url).acting_as(&user).await.assert_redirect();
    assert_eq!(AlertRule::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_rule_is_not_reachable_through_another_project(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let owner = project(&user).await?;
    let other = create!(Project {
        user_id: user.id,
        name: "Other",
        slug: "other",
        api_key_hash: "h2",
        environment: "staging"
    })
    .await?;
    let rule = rule_for(&owner).await?;

    app.delete(format!("/projects/{}/alert-rules/{}", other.id, rule.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(AlertRule::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_email_rule_needs_an_address_and_no_webhook(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;
    let url = format!("/projects/{}/alert-rules", project.id);
    let email_rule = |email: &str| json!({ "name": "Mail me", "level": "error", "threshold_count": 1, "window_minutes": 5, "channel": "email", "email": email });

    app.post(&url)
        .acting_as(&user)
        .form(email_rule(""))
        .await
        .assert_redirect();
    assert_eq!(AlertRule::query().count().await?, 0);

    app.post(&url)
        .acting_as(&user)
        .form(email_rule("ops@example.com"))
        .await
        .assert_redirect();
    let rule = AlertRule::query().first().await?.expect("a rule");
    assert_eq!(rule.channel, "email");
    assert_eq!(rule.email.as_deref(), Some("ops@example.com"));
    assert_eq!(rule.webhook_url, None);

    Ok(())
}

#[laravel::test]
async fn a_slack_rule_requires_a_slack_webhook_url(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;
    let project = project(&user).await?;
    let url = format!("/projects/{}/alert-rules", project.id);
    let slack_rule = |webhook: &str| json!({ "name": "Slack", "level": "error", "threshold_count": 1, "window_minutes": 5, "channel": "slack", "webhook_url": webhook });

    app.post(&url)
        .acting_as(&user)
        .form(slack_rule("https://example.com/hook"))
        .await
        .assert_redirect();
    assert_eq!(AlertRule::query().count().await?, 0);

    app.post(&url)
        .acting_as(&user)
        .form(slack_rule("https://hooks.slack.com/services/T/B/x"))
        .await
        .assert_redirect();
    assert_eq!(AlertRule::query().first().await?.expect("a rule").channel, "slack");

    Ok(())
}
