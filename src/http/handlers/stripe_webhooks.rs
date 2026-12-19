use laravel::prelude::*;
use serde_json::{Value, json};

use crate::billing;
use crate::config::services::Stripe;

fn reply(status: u16, body: Value) -> Response {
    Json(body).with_status(status).into_response()
}

/// Receives Stripe's events. Only a correctly signed, recent request is believed.
pub async fn store(request: Request) -> laravel::Result<Response> {
    let Some(secret) = laravel::config().section::<Stripe>().webhook_secret.clone() else {
        return Ok(reply(503, json!({ "error": "billing_not_configured" })));
    };

    let payload = request.content().or_abort(400)?;
    let signature = request.header("Stripe-Signature").unwrap_or_default();

    if !billing::signature_valid(
        payload.as_ref(),
        signature,
        &secret,
        laravel::now().timestamp().as_second(),
    ) {
        return Ok(reply(400, json!({ "error": "invalid_signature" })));
    }

    let event: Value = serde_json::from_slice(payload.as_ref())?;
    billing::apply(&event).await?;

    Ok(reply(200, json!({ "received": true })))
}
