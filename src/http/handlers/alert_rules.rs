use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::access::ensure_owner;
use crate::alerts::ensure_slack_url;
use crate::http::handlers::projects;
use crate::models::{AlertRule, Integration, Project, User};
use crate::plans;

#[laravel::input(fills = AlertRule)]
#[validate(authenticated)]
pub struct AlertRuleInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of(["info", "warning", "error", "critical"]))]
    pub level: String,
    #[validate(required, min_value(1))]
    pub threshold_count: i64,
    #[validate(required, min_value(1), max_value(1440))]
    pub window_minutes: i64,
    #[validate(exists(Integration::id))]
    pub integration_id: Option<i64>,
    #[serde(default = "default_channel")]
    #[validate(one_of(["webhook", "slack", "email"]))]
    pub channel: String,
    #[validate(url("https", "http"), max_length(2048))]
    pub webhook_url: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[serde(default)]
    pub is_enabled: bool,
}

fn default_channel() -> String {
    "webhook".into()
}

/// A rule alerts through one of the user's integrations, or through its own destination when it has none.
async fn ensure_destination(user: &User, input: &AlertRuleInput) -> laravel::Result<()> {
    if let Some(id) = input.integration_id {
        let integration = Integration::find(id).await?.or_abort(404)?;

        return ensure_owner(user, &integration);
    }

    let plan = plans::for_user(user);
    if !plan.allows_channel(&input.channel) {
        invalid!(channel => format!("{} is not part of the {} plan. Upgrade to use it.", input.channel, plan.name));
    }

    let filled = |value: &Option<String>| value.as_deref().is_some_and(|value| !value.is_empty());

    if input.channel == "email" {
        if !filled(&input.email) {
            invalid!(email => "Choose an integration or enter an email address.");
        }
    } else if !filled(&input.webhook_url) {
        invalid!(webhook_url => "Choose an integration or enter a webhook URL.");
    }

    ensure_slack_url(&input.channel, input.webhook_url.as_deref())
}

/// A rule is only reachable through the project that owns it.
fn ensure_belongs_to(rule: &AlertRule, project: &Project) -> laravel::Result<()> {
    laravel::abort_unless(rule.project_id == project.id, 404)
}

pub async fn store(
    user: Authenticated<User>,
    project: Project,
    Valid(input): Valid<AlertRuleInput>,
) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    ensure_destination(&user, &input).await?;

    create!(AlertRule {
        project_id: project.id,
        ..input
    })
    .await?;

    inertia::flash("toast", "Alert rule created")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn update(
    user: Authenticated<User>,
    project: Project,
    mut rule: AlertRule,
    Valid(input): Valid<AlertRuleInput>,
) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    ensure_belongs_to(&rule, &project)?;
    ensure_destination(&user, &input).await?;

    update!(rule { ..input }).await?;

    inertia::flash("toast", "Alert rule updated")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn destroy(user: Authenticated<User>, project: Project, rule: AlertRule) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    ensure_belongs_to(&rule, &project)?;

    rule.delete().await?;

    inertia::flash("toast", "Alert rule deleted")?;

    Ok(redirect!(projects::show, &project))
}
