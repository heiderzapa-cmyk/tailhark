use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use tracing::warn;

use crate::access::ensure_owner;
use crate::alerts::{Alert, Destination, send};
use crate::http::handlers::{dashboard, integrations};
use crate::models::{Integration, User};

/// Sends a sample alert so the user can check the destination before relying on it.
pub async fn store(user: Authenticated<User>, integration: Integration) -> laravel::Result<Redirect> {
    ensure_owner(&user, &integration)?;
    let alert = Alert {
        rule: "Test alert".into(),
        project: "Tailhark".into(),
        project_id: 0,
        level: "error".into(),
        count: 1,
        threshold_count: 1,
        window_minutes: 5,
        url: route!(dashboard::show)?,
    };
    let destination = Destination {
        channel: &integration.channel,
        webhook_url: integration.webhook_url.as_deref(),
        email: integration.email.as_deref(),
    };

    match send(&destination, &alert).await {
        Ok(true) => inertia::flash("toast", format!("Test sent to {}", integration.name))?,
        Ok(false) => inertia::flash("toast_error", format!("{} rejected the test message", integration.name))?,
        Err(error) => {
            warn!(integration_id = integration.id, %error, "Integration test failed");
            inertia::flash("toast_error", format!("Could not reach {}", integration.name))?;
        }
    }

    Ok(redirect!(integrations::index))
}
