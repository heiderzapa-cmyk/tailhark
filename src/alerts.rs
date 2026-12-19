//! Delivery of one alert through a channel, shared by the rule evaluator and the integration test button.

use laravel::http::client;
use laravel::mail;
use serde_json::{Value, json};

use crate::mail::AlertFiredMail;

pub const CHANNELS: [&str; 3] = ["webhook", "slack", "email"];

/// Where an alert goes: an integration, or the legacy fields stored on a rule.
pub struct Destination<'a> {
    pub channel: &'a str,
    pub webhook_url: Option<&'a str>,
    pub email: Option<&'a str>,
}

pub struct Alert {
    pub rule: String,
    pub project: String,
    pub project_id: i64,
    pub level: String,
    pub count: i64,
    pub threshold_count: i64,
    pub window_minutes: i64,
    pub url: String,
}

/// Slack only accepts messages on its own incoming-webhook URLs.
pub fn ensure_slack_url(channel: &str, webhook_url: Option<&str>) -> laravel::Result<()> {
    if channel == "slack" && !webhook_url.unwrap_or_default().starts_with("https://hooks.slack.com/") {
        laravel::validation::invalid!(webhook_url => "Use a Slack incoming webhook URL (https://hooks.slack.com/...).");
    }

    Ok(())
}

/// Sends the alert. `Ok(false)` means the destination rejected it.
pub async fn send(destination: &Destination<'_>, alert: &Alert) -> laravel::Result<bool> {
    match destination.channel {
        "email" => send_email(destination, alert).await.map(|()| true),
        "slack" => post(destination, slack_message(alert)).await,
        _ => post(destination, webhook_payload(alert)).await,
    }
}

async fn post(destination: &Destination<'_>, body: Value) -> laravel::Result<bool> {
    let url = destination
        .webhook_url
        .ok_or_else(|| laravel::abort_with(500, "The destination has no URL"))?;

    Ok(client::post(url).json(body).await?.successful())
}

fn webhook_payload(alert: &Alert) -> Value {
    json!({
        "rule": alert.rule,
        "project_id": alert.project_id,
        "level": alert.level,
        "count": alert.count,
        "window_minutes": alert.window_minutes,
    })
}

fn slack_message(alert: &Alert) -> Value {
    json!({
        "text": format!(
            ":rotating_light: *{}* ({}): {} `{}` events in the last {} minutes (threshold {}).",
            alert.rule, alert.project, alert.count, alert.level, alert.window_minutes, alert.threshold_count,
        ),
    })
}

async fn send_email(destination: &Destination<'_>, alert: &Alert) -> laravel::Result<()> {
    let address = destination
        .email
        .ok_or_else(|| laravel::abort_with(500, "The destination has no email address"))?;

    mail::to(address)
        .send(AlertFiredMail {
            rule: alert.rule.clone(),
            project: alert.project.clone(),
            level: alert.level.clone(),
            count: alert.count,
            window_minutes: alert.window_minutes,
            url: alert.url.clone(),
        })
        .await?;

    Ok(())
}
