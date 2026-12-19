use laravel::model::create;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use tracing::warn;

use crate::alerts::{Alert, Destination, send};
use crate::events::AlertFired;
use crate::http::handlers::projects;
use crate::models::{AlertRule, AlertTriggered, Integration, LogEntry, Project};

#[derive(Queueable)]
pub struct EvaluateAlertRules {
    pub project_id: i64,
}

#[job]
impl EvaluateAlertRules {
    async fn handle(self) -> laravel::Result<()> {
        let rules = AlertRule::query()
            .filter(AlertRule::project_id.eq(self.project_id) & AlertRule::is_enabled.eq(true))
            .get()
            .await?;

        for rule in rules {
            fire_if_threshold_reached(&rule).await?;
        }

        Ok(())
    }
}

async fn fire_if_threshold_reached(rule: &AlertRule) -> laravel::Result<()> {
    let integration = match rule.integration_id {
        Some(id) => Integration::find(id).await?,
        None => None,
    };
    // A paused integration silences every rule that uses it.
    if integration.as_ref().is_some_and(|integration| !integration.is_enabled) {
        return Ok(());
    }
    let destination = match &integration {
        Some(integration) => Destination {
            channel: &integration.channel,
            webhook_url: integration.webhook_url.as_deref(),
            email: integration.email.as_deref(),
        },
        None => Destination {
            channel: &rule.channel,
            webhook_url: rule.webhook_url.as_deref(),
            email: rule.email.as_deref(),
        },
    };

    let window_start = laravel::now().minus(rule.window_minutes.minutes()).timestamp();

    let count = LogEntry::query()
        .filter(
            LogEntry::project_id.eq(rule.project_id)
                & LogEntry::level.eq(rule.level.as_str())
                & LogEntry::occurred_at.ge(window_start),
        )
        .count()
        .await? as i64;

    if count < rule.threshold_count {
        return Ok(());
    }

    // One alert per rule per window, so a burst of errors doesn't spam the webhook.
    let already_fired = AlertTriggered::query()
        .filter(AlertTriggered::alert_rule_id.eq(rule.id) & AlertTriggered::triggered_at.ge(window_start))
        .count()
        .await?
        > 0;

    if already_fired {
        return Ok(());
    }

    let project = Project::find(rule.project_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let alert = Alert {
        rule: rule.name.clone(),
        project: project.name.clone(),
        project_id: project.id,
        level: rule.level.clone(),
        count,
        threshold_count: rule.threshold_count,
        window_minutes: rule.window_minutes,
        url: route!(projects::show, &project)?,
    };

    let delivered = match send(&destination, &alert).await {
        Ok(delivered) => delivered,
        Err(error) => {
            warn!(rule_id = rule.id, channel = destination.channel, %error, "Alert delivery failed");
            false
        }
    };

    create!(AlertTriggered {
        alert_rule_id: rule.id,
        project_id: rule.project_id,
        triggered_count: count,
        status: if delivered { "sent" } else { "failed" },
        triggered_at: laravel::now().timestamp(),
    })
    .await?;

    AlertFired {
        user_id: project.user_id,
        project_id: rule.project_id,
        rule: rule.name.clone(),
        count,
    }
    .dispatch()
    .await?;

    Ok(())
}
