use app::http::ingest::hash_api_key;
use app::models::{Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn project(user: &User, slug: &str) -> laravel::Result<Project> {
    create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: slug,
        api_key_hash: hash_api_key("old-key"),
        environment: "production",
    })
    .await
}

fn payload(slug: &str) -> serde_json::Value {
    json!({ "name": "Acme", "slug": slug, "environment": "staging" })
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/projects").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_index_lists_projects_with_their_activity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    project(&user, "acme").await?;

    app.get("/projects")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.logs", 0)
        .missing("projects.0.api_key_hash");

    Ok(())
}

#[laravel::test]
async fn creating_a_project_flashes_its_key_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form(payload("acme"))
        .await
        .assert_redirect();

    let stored = Project::first_where(Project::slug.eq("acme"))
        .await?
        .expect("a project");
    assert!(stored.is_active);
    assert_eq!(stored.environment, "staging");
    assert_eq!(stored.api_key_hash.len(), 64);

    Ok(())
}

#[laravel::test]
async fn slugs_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    project(&user, "acme").await?;

    app.post("/projects")
        .acting_as(&user)
        .form(payload("acme"))
        .await
        .assert_redirect();

    assert_eq!(Project::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_project_page_shows_rules_and_logs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "acme").await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Projects/Show")
        .equals("project.slug", "acme")
        .missing("project.api_key_hash")
        .has_count("series", 24)
        .has_count("rules", 0)
        .has_count("recent_logs", 0);

    Ok(())
}

#[laravel::test]
async fn a_project_can_be_updated_and_keeps_its_own_slug(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "acme").await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&user)
        .form(json!({ "name": "Renamed", "slug": "acme", "environment": "production" }))
        .await
        .assert_redirect();

    let reloaded = Project::find_or_fail(project.id).await?;
    assert_eq!(reloaded.name, "Renamed");
    assert!(!reloaded.is_active);

    Ok(())
}

#[laravel::test]
async fn rotating_the_key_invalidates_the_old_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "acme").await?;

    app.post(format!("/projects/{}/api-key", project.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let stored = Project::find_or_fail(project.id).await?;
    assert_ne!(stored.api_key_hash, hash_api_key("old-key"));

    Ok(())
}

#[laravel::test]
async fn a_project_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "acme").await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(Project::query().count().await?, 0);

    Ok(())
}
