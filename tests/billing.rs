use app::billing::{sign, signature_valid};
use app::models::User;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const SECRET: &str = "whsec_test";

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

async fn webhook(app: &Application, event: Value) -> laravel::testing::TestResponse {
    let payload = event.to_string();

    app.post("/api/webhooks/stripe")
        .header("content-type", "application/json")
        .header("Stripe-Signature", sign(payload.as_bytes(), SECRET, now()))
        .body(payload)
        .await
}

async fn reload(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.expect("the user"))
}

fn subscription(event: &str, customer: &str, price: &str, status: &str, user_id: u64) -> Value {
    json!({
        "type": event,
        "data": { "object": {
            "id": "sub_1",
            "customer": customer,
            "status": status,
            "metadata": { "user_id": user_id.to_string() },
            "items": { "data": [{ "price": { "id": price } }] },
        } },
    })
}

#[test]
fn a_valid_signature_is_accepted() {
    let payload = br#"{"type":"x"}"#;

    assert!(signature_valid(payload, &sign(payload, SECRET, 1_000), SECRET, 1_000));
}

#[test]
fn a_wrong_secret_a_changed_payload_or_a_replay_is_refused() {
    let payload = br#"{"type":"x"}"#;
    let header = sign(payload, SECRET, 1_000);

    assert!(!signature_valid(payload, &header, "whsec_other", 1_000));
    assert!(!signature_valid(br#"{"type":"y"}"#, &header, SECRET, 1_000));
    assert!(!signature_valid(payload, &header, SECRET, 1_000 + 301), "too old");
    assert!(!signature_valid(payload, "garbage", SECRET, 1_000));
    assert!(!signature_valid(payload, "t=1000,v1=zz", SECRET, 1_000), "not hex");
    assert!(!signature_valid(payload, "v1=abcd", SECRET, 1_000), "no timestamp");
}

#[test]
fn any_one_of_several_signatures_is_enough() {
    let payload = br#"{"type":"x"}"#;
    let good = sign(payload, SECRET, 1_000);
    let header = format!("t=1000,v1=00ff,{}", good.split_once(',').unwrap().1);

    assert!(signature_valid(payload, &header, SECRET, 1_000));
}

#[laravel::test]
async fn unsigned_or_badly_signed_events_change_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let event = subscription("customer.subscription.updated", "cus_1", "price_pro", "active", user.id).to_string();

    app.post("/api/webhooks/stripe")
        .header("content-type", "application/json")
        .body(event.clone())
        .await
        .assert_status(400);
    app.post("/api/webhooks/stripe")
        .header("content-type", "application/json")
        .header("Stripe-Signature", sign(event.as_bytes(), "whsec_attacker", now()))
        .body(event)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_signature");

    assert_eq!(reload(&user).await?.plan, "free");

    Ok(())
}

#[laravel::test]
async fn a_completed_checkout_moves_the_account_to_the_plan(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    webhook(
        &app,
        json!({
            "type": "checkout.session.completed",
            "data": { "object": {
                "mode": "subscription",
                "customer": "cus_1",
                "subscription": "sub_1",
                "client_reference_id": user.id.to_string(),
                "metadata": { "plan": "pro" },
            } },
        }),
    )
    .await
    .assert_ok();

    let user = reload(&user).await?;
    assert_eq!(user.plan, "pro");
    assert_eq!(user.stripe_customer_id.as_deref(), Some("cus_1"));
    assert_eq!(user.stripe_subscription_id.as_deref(), Some("sub_1"));
    assert_eq!(user.subscription_status.as_deref(), Some("active"));

    Ok(())
}

#[laravel::test]
async fn subscription_changes_follow_the_price_and_status(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro", stripe_customer_id: "cus_1" }).await?;

    webhook(
        &app,
        subscription(
            "customer.subscription.updated",
            "cus_1",
            "price_team",
            "active",
            user.id,
        ),
    )
    .await
    .assert_ok();
    assert_eq!(reload(&user).await?.plan, "team");

    // A failed payment keeps the plan while Stripe retries, but is recorded.
    webhook(
        &app,
        subscription(
            "customer.subscription.updated",
            "cus_1",
            "price_team",
            "past_due",
            user.id,
        ),
    )
    .await
    .assert_ok();
    let user_now = reload(&user).await?;
    assert_eq!(user_now.plan, "team");
    assert_eq!(user_now.subscription_status.as_deref(), Some("past_due"));

    webhook(
        &app,
        subscription(
            "customer.subscription.updated",
            "cus_1",
            "price_team",
            "canceled",
            user.id,
        ),
    )
    .await
    .assert_ok();
    assert_eq!(reload(&user).await?.plan, "free");

    Ok(())
}

#[laravel::test]
async fn the_account_is_found_by_metadata_before_the_customer_is_stored(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    webhook(
        &app,
        subscription(
            "customer.subscription.created",
            "cus_new",
            "price_pro",
            "active",
            user.id,
        ),
    )
    .await
    .assert_ok();

    let user = reload(&user).await?;
    assert_eq!(user.plan, "pro");
    assert_eq!(user.stripe_customer_id.as_deref(), Some("cus_new"));

    Ok(())
}

#[laravel::test]
async fn a_deleted_subscription_returns_to_the_free_plan(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { plan: "team", stripe_customer_id: "cus_1", stripe_subscription_id: "sub_1" }).await?;

    webhook(
        &app,
        subscription(
            "customer.subscription.deleted",
            "cus_1",
            "price_team",
            "canceled",
            user.id,
        ),
    )
    .await
    .assert_ok();

    let user = reload(&user).await?;
    assert_eq!(user.plan, "free");
    assert_eq!(user.stripe_subscription_id, None);

    Ok(())
}

#[laravel::test]
async fn unknown_prices_and_unrelated_events_are_ignored(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro", stripe_customer_id: "cus_1" }).await?;

    webhook(
        &app,
        subscription(
            "customer.subscription.updated",
            "cus_1",
            "price_mystery",
            "active",
            user.id,
        ),
    )
    .await
    .assert_ok();
    webhook(&app, json!({ "type": "invoice.paid", "data": { "object": {} } }))
        .await
        .assert_ok();
    webhook(
        &app,
        subscription(
            "customer.subscription.updated",
            "cus_nobody",
            "price_team",
            "active",
            999_999,
        ),
    )
    .await
    .assert_ok();

    assert_eq!(reload(&user).await?.plan, "pro");

    Ok(())
}

#[laravel::test]
async fn checkout_sends_the_user_to_stripe_with_their_plan(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake().with(
        "api.stripe.com/v1/checkout/sessions",
        json!({ "id": "cs_1", "url": "https://checkout.stripe.com/c/pay/cs_1" }),
    );

    app.post("/billing/checkout/pro")
        .acting_as(&user)
        .await
        .assert_redirect_to("https://checkout.stripe.com/c/pay/cs_1");

    http.assert_sent(|request| {
        let data = request.data();

        request.has_header("Authorization", "Bearer sk_test_dummy")
            && data["mode"] == "subscription"
            && data["line_items[0][price]"] == "price_pro"
            && data["customer_email"] == user.email.as_str()
            && data["client_reference_id"] == user.id.to_string().as_str()
            && data["metadata[plan]"] == "pro"
            && data["success_url"]
                .as_str()
                .is_some_and(|url| url.ends_with("/billing?checkout=success"))
    });

    Ok(())
}

#[laravel::test]
async fn checkout_reuses_an_existing_stripe_customer(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { stripe_customer_id: "cus_1" }).await?;
    let http = client::fake().with(
        "api.stripe.com/*",
        json!({ "url": "https://checkout.stripe.com/c/pay/cs_2" }),
    );

    app.post("/billing/checkout/team")
        .acting_as(&user)
        .await
        .assert_redirect();

    http.assert_sent(|request| request.data()["customer"] == "cus_1" && request.data().get("customer_email").is_none());

    Ok(())
}

#[laravel::test]
async fn checkout_is_refused_without_calling_stripe_when_it_makes_no_sense(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let subscribed = create!(User::factory() { stripe_subscription_id: "sub_1" }).await?;
    let http = client::fake();

    app.post("/billing/checkout/free")
        .acting_as(&user)
        .await
        .assert_redirect();
    app.post("/billing/checkout/enterprise")
        .acting_as(&user)
        .await
        .assert_status(404);
    app.post("/billing/checkout/pro")
        .acting_as(&subscribed)
        .await
        .assert_redirect();
    app.post("/billing/checkout/pro").await.assert_redirect_to("/login");

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_portal_opens_for_customers_only(app: Application) -> laravel::Result<()> {
    let customer = create!(User::factory() { stripe_customer_id: "cus_1" }).await?;
    let stranger = User::factory().create().await?;
    let http = client::fake().with(
        "api.stripe.com/v1/billing_portal/sessions",
        json!({ "url": "https://billing.stripe.com/p/session/s_1" }),
    );

    app.post("/billing/portal").acting_as(&stranger).await.assert_redirect();
    http.assert_nothing_sent();

    app.post("/billing/portal")
        .acting_as(&customer)
        .await
        .assert_redirect_to("https://billing.stripe.com/p/session/s_1");
    http.assert_sent(|request| request.data()["customer"] == "cus_1" && request.data()["return_url"].is_string());

    Ok(())
}

#[laravel::test]
async fn the_billing_page_says_what_can_be_bought(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro", stripe_customer_id: "cus_1", stripe_subscription_id: "sub_1", subscription_status: "past_due" }).await?;

    app.get("/billing")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Billing")
        .has_count("subscription.purchasable", 2)
        .equals("subscription.has_subscription", true)
        .equals("subscription.can_manage", true)
        .equals("subscription.status", "past_due");

    Ok(())
}
