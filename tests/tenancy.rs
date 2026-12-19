use app::http::ingest::hash_api_key;
use app::models::{Integration, LogEntry, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn project_of(user: &User, slug: &str) -> laravel::Result<Project> {
    let project = create!(Project {
        user_id: user.id,
        name: slug,
        slug: slug,
        api_key_hash: hash_api_key(slug),
        environment: "production",
    })
    .await?;

    create!(LogEntry {
        project_id: project.id,
        level: "error",
        message: format!("boom in {slug}"),
        occurred_at: laravel::now().timestamp(),
    })
    .await?;

    Ok(project)
}

async fn two_accounts() -> laravel::Result<(User, Project, User, Project)> {
    let ana = create!(User::factory() { plan: "pro" }).await?;
    let ben = create!(User::factory() { plan: "pro" }).await?;
    let ana_project = project_of(&ana, "ana-api").await?;
    let ben_project = project_of(&ben, "ben-api").await?;

    Ok((ana, ana_project, ben, ben_project))
}

#[laravel::test]
async fn lists_only_show_your_own_projects(app: Application) -> laravel::Result<()> {
    let (ana, _, _, _) = two_accounts().await?;

    app.get("/projects")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.slug", "ana-api");

    Ok(())
}

#[laravel::test]
async fn other_accounts_projects_answer_404(app: Application) -> laravel::Result<()> {
    let (ana, _, _, ben_project) = two_accounts().await?;
    let id = ben_project.id;

    app.get(format!("/projects/{id}"))
        .acting_as(&ana)
        .await
        .assert_status(404);
    app.get(format!("/projects/{id}/edit"))
        .acting_as(&ana)
        .await
        .assert_status(404);
    app.put(format!("/projects/{id}"))
        .acting_as(&ana)
        .form(json!({ "name": "Mine now", "slug": "ben-api", "environment": "production", "is_active": "1" }))
        .await
        .assert_status(404);
    app.post(format!("/projects/{id}/api-key"))
        .acting_as(&ana)
        .await
        .assert_status(404);
    app.delete(format!("/projects/{id}"))
        .acting_as(&ana)
        .await
        .assert_status(404);

    let untouched = Project::find(id).await?.expect("still there");
    assert_eq!(untouched.name, "ben-api");
    assert_eq!(untouched.api_key_hash, hash_api_key("ben-api"));

    Ok(())
}

#[laravel::test]
async fn nobody_creates_rules_on_other_accounts_projects(app: Application) -> laravel::Result<()> {
    let (ana, _, _, ben_project) = two_accounts().await?;

    app.post(format!("/projects/{}/alert-rules", ben_project.id))
        .acting_as(&ana)
        .form(json!({
            "name": "Spy", "level": "error", "threshold_count": 1, "window_minutes": 5,
            "channel": "email", "email": "ana@example.com"
        }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_and_logs_only_count_your_own_entries(app: Application) -> laravel::Result<()> {
    let (ana, _, _, _) = two_accounts().await?;

    app.get("/dashboard")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.logs", 1)
        .equals("stats.projects", 1)
        .has_count("recent_logs", 1)
        .equals("recent_logs.0.message", "boom in ana-api");

    app.get("/logs")
        .acting_as(&ana)
        .await
        .assert_inertia()
        .component("Logs/Index")
        .has_count("logs.data", 1)
        .has_count("projects", 1);

    Ok(())
}

#[laravel::test]
async fn filtering_by_someone_elses_project_shows_nothing(app: Application) -> laravel::Result<()> {
    let (ana, _, _, ben_project) = two_accounts().await?;

    app.get(format!("/logs?project={}", ben_project.id))
        .acting_as(&ana)
        .await
        .assert_inertia()
        .has_count("logs.data", 0);

    app.get(format!("/dashboard?project={}", ben_project.id))
        .acting_as(&ana)
        .await
        .assert_inertia()
        .equals("stats.logs", 0);

    Ok(())
}

#[laravel::test]
async fn integrations_are_private_to_their_owner(app: Application) -> laravel::Result<()> {
    let (ana, ana_project, ben, _) = two_accounts().await?;
    let mine = create!(Integration {
        user_id: ana.id,
        name: "Ana ops",
        channel: "email",
        email: "ana@example.com",
    })
    .await?;

    app.get("/integrations")
        .acting_as(&ben)
        .await
        .assert_inertia()
        .has_count("integrations", 0);

    app.put(format!("/integrations/{}", mine.id))
        .acting_as(&ben)
        .form(json!({ "name": "Hijacked", "channel": "email", "email": "ben@example.com", "is_enabled": "1" }))
        .await
        .assert_status(404);
    app.delete(format!("/integrations/{}", mine.id))
        .acting_as(&ben)
        .await
        .assert_status(404);
    app.post(format!("/integrations/{}/test", mine.id))
        .acting_as(&ben)
        .await
        .assert_status(404);

    // Ben cannot route his own alerts through Ana's integration either.
    let ben_project = Project::first_where(Project::user_id.eq(ben.id))
        .await?
        .expect("a project");
    app.post(format!("/projects/{}/alert-rules", ben_project.id))
        .acting_as(&ben)
        .form(json!({
            "name": "Borrowed", "level": "error", "threshold_count": 1, "window_minutes": 5,
            "integration_id": mine.id
        }))
        .await
        .assert_status(404);

    assert_eq!(ana_project.user_id, ana.id);
    assert_eq!(Integration::find(mine.id).await?.expect("kept").name, "Ana ops");

    Ok(())
}
