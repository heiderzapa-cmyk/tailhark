use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use laravel::validation::invalid;

use crate::access::{ensure_owner, project_ids};
use crate::alerts::ensure_slack_url;
use crate::http::handlers::integrations;
use crate::models::{AlertRule, Integration, User};
use crate::plans;

#[laravel::input(fills = Integration)]
#[validate(authenticated)]
pub struct IntegrationInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of(["webhook", "slack", "email"]))]
    pub channel: String,
    #[validate(required_unless(channel, "email"), url("https", "http"), max_length(2048))]
    pub webhook_url: Option<String>,
    #[validate(required_if(channel, "email"), email, max_length(255))]
    pub email: Option<String>,
    #[serde(default)]
    pub is_enabled: bool,
}

#[derive(Serialize)]
struct IntegrationSummary {
    #[serde(flatten)]
    integration: Integration,
    rules_count: i64,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let mut rules_per_integration: HashMap<i64, i64> = HashMap::new();
    let rules = AlertRule::query()
        .filter(AlertRule::project_id.is_in(project_ids(&user).await?))
        .get()
        .await?;
    for rule in rules {
        if let Some(id) = rule.integration_id {
            *rules_per_integration.entry(id).or_default() += 1;
        }
    }

    let integrations: Vec<IntegrationSummary> = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .order_by(Integration::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|integration| IntegrationSummary {
            rules_count: rules_per_integration.get(&integration.id).copied().unwrap_or(0),
            integration,
        })
        .collect();

    Ok(inertia::render("Integrations/Index", props! { integrations }))
}

/// Channels beyond email are part of the paid plans.
fn ensure_channel_in_plan(user: &User, channel: &str) -> laravel::Result<()> {
    let plan = plans::for_user(user);
    if !plan.allows_channel(channel) {
        invalid!(channel => format!("{} is not part of the {} plan. Upgrade to use it.", channel, plan.name));
    }

    Ok(())
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<IntegrationInput>) -> laravel::Result<Redirect> {
    ensure_channel_in_plan(&user, &input.channel)?;
    ensure_slack_url(&input.channel, input.webhook_url.as_deref())?;

    create!(Integration {
        user_id: user.id,
        ..input
    })
    .await?;

    inertia::flash("toast", "Integration created")?;

    Ok(redirect!(integrations::index))
}

pub async fn update(
    user: Authenticated<User>,
    mut integration: Integration,
    Valid(input): Valid<IntegrationInput>,
) -> laravel::Result<Redirect> {
    ensure_owner(&user, &integration)?;
    ensure_channel_in_plan(&user, &input.channel)?;
    ensure_slack_url(&input.channel, input.webhook_url.as_deref())?;

    update!(integration { ..input }).await?;

    inertia::flash("toast", "Integration updated")?;

    Ok(redirect!(integrations::index))
}

/// An integration that rules still use can't be deleted, or those rules would silently stop alerting.
pub async fn destroy(user: Authenticated<User>, integration: Integration) -> laravel::Result<Redirect> {
    ensure_owner(&user, &integration)?;
    let in_use = AlertRule::query()
        .filter(AlertRule::integration_id.eq(integration.id))
        .count()
        .await?;

    if in_use > 0 {
        inertia::flash(
            "toast_error",
            format!(
                "{} is used by {in_use} alert rule(s). Reassign them first.",
                integration.name
            ),
        )?;
    } else {
        integration.delete().await?;
        inertia::flash("toast", "Integration deleted")?;
    }

    Ok(redirect!(integrations::index))
}
