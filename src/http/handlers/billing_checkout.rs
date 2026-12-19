use laravel::auth::Authenticated;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;

use crate::billing;
use crate::http::handlers::billing as billing_page;
use crate::models::User;
use crate::plans;

/// Starts a Stripe Checkout for the plan and sends the browser there.
pub async fn store(user: Authenticated<User>, Params(plan): Params<String>) -> laravel::Result<HttpResponse> {
    let plan = plans::find(&plan).or_abort(404)?;

    if user.stripe_subscription_id.is_some() {
        inertia::flash(
            "toast_error",
            "You already have a subscription. Use Manage subscription to change it.",
        )?;

        return inertia::location(route!(billing_page::show)?);
    }
    let Some(price) = billing::price_for(plan) else {
        inertia::flash(
            "toast_error",
            format!("Billing is not set up for the {} plan.", plan.name),
        )?;

        return inertia::location(route!(billing_page::show)?);
    };

    let back = route!(billing_page::show)?;
    let mut form = vec![
        ("mode".to_owned(), "subscription".to_owned()),
        ("line_items[0][price]".to_owned(), price),
        ("line_items[0][quantity]".to_owned(), "1".to_owned()),
        ("success_url".to_owned(), format!("{back}?checkout=success")),
        ("cancel_url".to_owned(), format!("{back}?checkout=cancelled")),
        ("client_reference_id".to_owned(), user.id.to_string()),
        ("metadata[plan]".to_owned(), plan.key.to_owned()),
        ("metadata[user_id]".to_owned(), user.id.to_string()),
        ("subscription_data[metadata][user_id]".to_owned(), user.id.to_string()),
    ];
    match &user.stripe_customer_id {
        Some(customer) => form.push(("customer".to_owned(), customer.clone())),
        None => form.push(("customer_email".to_owned(), user.email.clone())),
    }

    let session = billing::post("checkout/sessions", form).await?;
    let url = session["url"].as_str().or_abort(502)?;

    inertia::location(url)
}
