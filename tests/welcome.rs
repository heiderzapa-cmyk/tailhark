use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_lists_the_plans(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Welcome")
        .has_count("plans", 3)
        .equals("plans.0.key", "free")
        .equals("plans.1.price_usd", 19);
}

#[laravel::test]
async fn the_documentation_is_public(app: Application) {
    app.get("/docs")
        .await
        .assert_inertia()
        .component("Docs")
        .has_count("plans", 3);
}

#[laravel::test]
async fn the_billing_page_shows_plan_and_usage(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { plan: "pro" }).await?;

    app.get("/billing")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Billing")
        .equals("current.key", "pro")
        .equals("usage.projects", 0)
        .has_count("plans", 3);

    app.get("/billing").await.assert_redirect_to("/login");

    Ok(())
}
