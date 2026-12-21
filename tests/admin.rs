use app::http::ingest::hash_api_key;
use app::models::{Project, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn project_of(user: &User, slug: &str) -> laravel::Result<Project> {
    create!(Project {
        user_id: user.id,
        name: "Acme",
        slug: slug,
        api_key_hash: hash_api_key("secret"),
        environment: "production",
    })
    .await
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user { is_admin: true }).await?;
    Ok(user)
}

#[laravel::test]
async fn users_are_not_administrators_by_default(_app: Application) -> laravel::Result<()> {
    assert!(!User::factory().create().await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn admins_see_every_project_but_cannot_change_them(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let project = project_of(&owner, "theirs").await?;
    let admin = admin().await?;

    app.get("/projects")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.owner", owner.name.as_str());

    app.get(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Projects/Show")
        .equals("can_manage", false);

    app.get(format!("/projects/{}/edit", project.id))
        .acting_as(&admin)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_see_other_projects(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let project = project_of(&owner, "theirs").await?;
    let stranger = User::factory().create().await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&stranger)
        .await
        .assert_status(404);

    Ok(())
}
