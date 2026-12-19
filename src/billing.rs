//! Subscriptions through Stripe: calling its API and applying the events it sends back.
//!
//! Stripe is the source of truth. The app never changes a plan because a user came back from the
//! payment page; only a signed webhook does, so a plan can't be gained by visiting a URL.

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use laravel::model::update;
use serde_json::Value;
use sha2::Sha256;
use tracing::warn;

use crate::config::services::Stripe;
use crate::models::User;
use crate::plans::{self, Plan};

/// How old a webhook may be before it is rejected as a replay.
const TOLERANCE_SECONDS: i64 = 300;

fn config() -> Stripe {
    laravel::config().section::<Stripe>().clone()
}

/// The Stripe price that sells `plan`, if billing is set up for it.
pub fn price_for(plan: &Plan) -> Option<String> {
    let stripe = config();
    stripe.secret.as_ref()?;

    match plan.key {
        "pro" => stripe.price_pro,
        "team" => stripe.price_team,
        _ => None,
    }
    .filter(|price| !price.is_empty())
}

fn plan_for_price(price: &str) -> Option<&'static Plan> {
    plans::PLANS
        .iter()
        .find(|plan| price_for(plan).as_deref() == Some(price))
}

/// Calls the Stripe API with a form body, as it expects.
pub async fn post(path: &str, form: Vec<(String, String)>) -> laravel::Result<Value> {
    let secret = config()
        .secret
        .ok_or_else(|| laravel::abort_with(503, "Billing is not configured"))?;

    let response = client::post(format!("https://api.stripe.com/v1/{path}"))
        .token(secret)
        .form(form)
        .await?;

    if !response.successful() {
        warn!(status = %response.status(), path, "Stripe rejected a request");

        return Err(laravel::abort_with(
            502,
            "The payment provider could not complete the request",
        ));
    }

    Ok(response.json::<Value>()?)
}

/// Checks Stripe's `Stripe-Signature` header: `t=<unix time>,v1=<hex HMAC-SHA256 of "t.payload">`.
pub fn signature_valid(payload: &[u8], header: &str, secret: &str, now: i64) -> bool {
    let mut timestamp = None;
    let mut signatures = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", value)) => timestamp = value.parse::<i64>().ok(),
            Some(("v1", value)) => signatures.push(value),
            _ => {}
        }
    }

    let Some(timestamp) = timestamp else {
        return false;
    };
    if (now - timestamp).abs() > TOLERANCE_SECONDS {
        return false;
    }

    // Stripe may send several signatures while a secret is being rolled; any one valid is enough.
    signatures.into_iter().any(|signature| {
        let Ok(expected) = hex::decode(signature) else {
            return false;
        };
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
            return false;
        };
        mac.update(timestamp.to_string().as_bytes());
        mac.update(b".");
        mac.update(payload);

        mac.verify_slice(&expected).is_ok()
    })
}

pub fn sign(payload: &[u8], secret: &str, timestamp: i64) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);

    format!("t={timestamp},v1={}", hex::encode(mac.finalize().into_bytes()))
}

fn text<'a>(value: &'a Value, path: &str) -> Option<&'a str> {
    path.split('.')
        .try_fold(value, |value, key| value.get(key))
        .and_then(Value::as_str)
}

async fn find_user(customer: Option<&str>, user_id: Option<&str>) -> laravel::Result<Option<User>> {
    if let Some(customer) = customer
        && let Some(user) = User::first_where(User::stripe_customer_id.eq(customer)).await?
    {
        return Ok(Some(user));
    }

    match user_id.and_then(|id| id.parse::<u64>().ok()) {
        Some(id) => User::find(id).await,
        None => Ok(None),
    }
}

/// Applies one Stripe event. Events that do not affect a plan are ignored.
pub async fn apply(event: &Value) -> laravel::Result<()> {
    let object = &event["data"]["object"];

    match text(event, "type") {
        Some("checkout.session.completed") if text(object, "mode") == Some("subscription") => {
            let Some(mut user) = find_user(text(object, "customer"), text(object, "client_reference_id")).await? else {
                return Ok(());
            };
            let plan = text(object, "metadata.plan")
                .and_then(plans::find)
                .map_or_else(|| user.plan.clone(), |plan| plan.key.to_owned());

            update!(user {
                stripe_customer_id: text(object, "customer"),
                stripe_subscription_id: text(object, "subscription"),
                subscription_status: "active",
                plan: plan,
            })
            .await?;
        }
        Some("customer.subscription.created" | "customer.subscription.updated") => {
            let Some(mut user) = find_user(text(object, "customer"), text(object, "metadata.user_id")).await? else {
                return Ok(());
            };
            let status = text(object, "status").unwrap_or("incomplete");
            let paying = matches!(status, "active" | "trialing" | "past_due");
            let price = object["items"]["data"][0]["price"]["id"].as_str().unwrap_or_default();

            let plan = if paying {
                match plan_for_price(price) {
                    Some(plan) => plan.key.to_owned(),
                    None => {
                        warn!(price, "A subscription uses a price that matches no plan");
                        user.plan.clone()
                    }
                }
            } else if matches!(status, "canceled" | "unpaid" | "incomplete_expired") {
                "free".to_owned()
            } else {
                user.plan.clone()
            };

            update!(user {
                stripe_customer_id: text(object, "customer"),
                stripe_subscription_id: text(object, "id"),
                subscription_status: status,
                plan: plan,
            })
            .await?;
        }
        Some("customer.subscription.deleted") => {
            let Some(mut user) = find_user(text(object, "customer"), text(object, "metadata.user_id")).await? else {
                return Ok(());
            };

            update!(user {
                stripe_subscription_id: None::<String>,
                subscription_status: "canceled",
                plan: "free",
            })
            .await?;
        }
        _ => {}
    }

    Ok(())
}
