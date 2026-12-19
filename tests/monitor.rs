use app::models::{LogEntry, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn project_with_logs(user: &User) -> laravel::Result<Project> {
    let project = create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: "acme",
        api_key_hash: "hash",
        environment: "production",
    })
    .await?;

    for (level, message) in [("info", "Started"), ("error", "Boom"), ("critical", "Down")] {
        create!(LogEntry {
            project_id: project.id,
            level: level,
            message: message,
            occurred_at: laravel::now().timestamp(),
        })
        .await?;
    }

    Ok(project)
}

#[laravel::test]
async fn the_login_page_renders_for_guests(app: Application) {
    app.get("/login").await.assert_inertia().component("auth/Login");
}

#[laravel::test]
async fn a_user_can_sign_in_and_out(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "jane@example.com" }).await?;

    let login = app
        .post("/login")
        .form(json!({ "email": "jane@example.com", "password": "password" }))
        .await;
    login.assert_redirect_to("/dashboard");

    let dashboard = app.get("/dashboard").with_cookies_from(&login).await;
    dashboard.assert_ok();

    app.post("/logout")
        .with_cookies_from(&dashboard)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn wrong_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "jane@example.com" }).await?;

    app.post("/login")
        .form(json!({ "email": "jane@example.com", "password": "nope" }))
        .await
        .assert_redirect();

    app.get("/dashboard").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_summarises_recent_activity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    project_with_logs(&user).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.logs", 3)
        .equals("stats.errors", 2)
        .has_count("series", 24)
        .has_count("recent_logs", 3)
        .first("top_projects", |project| project.equals("errors", 2).etc());

    Ok(())
}

#[laravel::test]
async fn logs_can_be_filtered_by_level_and_text(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    project_with_logs(&user).await?;

    app.get("/logs?level=error")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Logs/Index")
        .has_count("logs.data", 1);

    app.get("/logs?q=Dow")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("logs.data", 1)
        .equals("logs.data.0.message", "Down");

    Ok(())
}

#[laravel::test]
async fn a_visitor_can_register_and_is_signed_in(app: Application) -> laravel::Result<()> {
    app.get("/register").await.assert_inertia().component("auth/Register");

    let response = app
        .post("/register")
        .form(json!({
            "name": "Jane",
            "email": "Jane@Example.com",
            "password": "s3cret-passw0rd",
            "password_confirmation": "s3cret-passw0rd",
        }))
        .await;
    response.assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("jane@example.com"))
        .await?
        .expect("a user");
    assert_eq!(user.name, "Jane");

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn registration_rejects_duplicates_and_mismatched_passwords(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "jane@example.com" }).await?;

    for (email, confirmation) in [
        ("jane@example.com", "s3cret-passw0rd"),
        ("new@example.com", "different"),
    ] {
        app.post("/register")
            .form(json!({
                "name": "Jane",
                "email": email,
                "password": "s3cret-passw0rd",
                "password_confirmation": confirmation,
            }))
            .await
            .assert_redirect();
    }

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
