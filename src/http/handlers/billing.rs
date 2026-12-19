use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::billing;
use crate::models::User;
use crate::plans::{self, PLANS};

/// The account's plan against its usage, with the way to pay for a bigger one when billing is set up.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let current = plans::for_user(&user);
    let usage = plans::usage(&user).await?;

    let purchasable: Vec<&str> = PLANS
        .iter()
        .filter(|plan| billing::price_for(plan).is_some())
        .map(|plan| plan.key)
        .collect();
    let subscription = json!({
        "purchasable": purchasable,
        "has_subscription": user.stripe_subscription_id.is_some(),
        "can_manage": user.stripe_customer_id.is_some(),
        "status": user.subscription_status,
    });

    Ok(inertia::render(
        "Billing",
        props! {
            current,
            usage => json!({ "projects": usage.projects, "events_today": usage.events_today }),
            plans => PLANS,
            subscription,
        },
    ))
}
