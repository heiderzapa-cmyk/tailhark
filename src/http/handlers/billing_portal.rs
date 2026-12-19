use laravel::auth::Authenticated;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;

use crate::billing;
use crate::http::handlers::billing as billing_page;
use crate::models::User;

/// Opens Stripe's customer portal, where the user changes plan, updates the card or cancels.
pub async fn store(user: Authenticated<User>) -> laravel::Result<HttpResponse> {
    let Some(customer) = &user.stripe_customer_id else {
        inertia::flash("toast_error", "You have no subscription to manage yet.")?;

        return inertia::location(route!(billing_page::show)?);
    };

    let session = billing::post(
        "billing_portal/sessions",
        vec![
            ("customer".to_owned(), customer.clone()),
            ("return_url".to_owned(), route!(billing_page::show)?),
        ],
    )
    .await?;
    let url = session["url"].as_str().or_abort(502)?;

    inertia::location(url)
}
