use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;

use crate::access::{ensure_can_view, ensure_owner};
use crate::http::handlers::dashboard::{counts_by_project, hourly_series, log_rows, project_names};
use crate::http::handlers::projects;
use crate::http::ingest::{generate_api_key, hash_api_key};
use crate::models::{AlertRule, Integration, LogEntry, Project, User};
use crate::plans;

const ENVIRONMENTS: [&str; 3] = ["production", "staging", "development"];

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct NewProject {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255), ascii, alpha_dash, unique(Project::slug))]
    pub slug: String,
    #[validate(required, one_of(["production", "staging", "development"]))]
    pub environment: String,
}

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct ProjectChanges {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255), ascii, alpha_dash, unique(Project::slug, ignore = route))]
    pub slug: String,
    #[validate(required, one_of(["production", "staging", "development"]))]
    pub environment: String,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Serialize)]
struct ProjectSummary {
    #[serde(flatten)]
    project: Project,
    logs: i64,
    errors: i64,
    owner: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let since = laravel::now().minus(24.hours()).timestamp();
    let mut query = Project::query().order_by(Project::name.asc());
    if !user.is_admin {
        query = query.filter(Project::user_id.eq(user.id));
    }
    let records = query.get().await?;

    let ids: Vec<i64> = records.iter().map(|project| project.id).collect();
    let ids = if ids.is_empty() { vec![0] } else { ids };
    let totals = counts_by_project(since, None, &ids).await?;
    let errors = counts_by_project(since, Some(&["error", "critical"]), &ids).await?;

    let owners: HashMap<u64, String> = if user.is_admin {
        let owner_ids: Vec<u64> = records.iter().map(|project| project.user_id).collect();
        User::query()
            .filter(User::id.is_in(owner_ids))
            .get()
            .await?
            .into_iter()
            .map(|owner| (owner.id, owner.name))
            .collect()
    } else {
        HashMap::new()
    };

    let projects: Vec<ProjectSummary> = records
        .into_iter()
        .map(|project| ProjectSummary {
            logs: totals.get(&project.id).copied().unwrap_or(0),
            errors: errors.get(&project.id).copied().unwrap_or(0),
            owner: owners.get(&project.user_id).cloned(),
            project,
        })
        .collect();

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn create(_user: Authenticated<User>) -> Page {
    inertia::render("Projects/Create", props! { environments => ENVIRONMENTS })
}

/// The raw API key is flashed once, because only its hash is stored.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Redirect> {
    let plan = plans::for_user(&user);
    let current = Project::query().filter(Project::user_id.eq(user.id)).count().await?;
    if !plan.allows_another_project(current) {
        invalid!(name => format!("The {} plan includes {} project(s). Upgrade to add more.", plan.name, plan.max_projects.unwrap_or_default()));
    }

    let api_key = generate_api_key();
    let project = create!(Project {
        user_id: user.id,
        api_key_hash: hash_api_key(&api_key),
        ..input
    })
    .await?;

    inertia::flash("api_key", api_key)?;
    inertia::flash("toast", "Project created")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn show(user: Authenticated<User>, project: Project) -> laravel::Result<Page> {
    ensure_can_view(&user, &project)?;
    let can_manage = project.user_id == user.id;
    let since = laravel::now().minus(24.hours()).timestamp();
    let now = laravel::now().timestamp();
    let names = project_names(std::slice::from_ref(&project));

    let recent = LogEntry::query()
        .filter(LogEntry::project_id.eq(project.id) & LogEntry::occurred_at.ge(since))
        .get()
        .await?;
    let errors = recent
        .iter()
        .filter(|entry| matches!(entry.level.as_str(), "error" | "critical"))
        .count();
    let stats = json!({ "logs": recent.len(), "errors": errors });
    let series = hourly_series(now, recent);

    let recent_logs = log_rows(
        LogEntry::query()
            .filter(LogEntry::project_id.eq(project.id))
            .order_by(LogEntry::occurred_at.desc())
            .limit(10)
            .get()
            .await?,
        &names,
    );

    let rules = AlertRule::query()
        .filter(AlertRule::project_id.eq(project.id))
        .order_by(AlertRule::id.asc())
        .get()
        .await?;

    let integrations = Integration::query()
        .filter(Integration::user_id.eq(project.user_id))
        .order_by(Integration::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|integration| json!({ "id": integration.id, "name": integration.name, "channel": integration.channel }))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Projects/Show",
        props! { project, stats, series, recent_logs, rules, integrations, can_manage },
    ))
}

pub async fn edit(user: Authenticated<User>, project: Project) -> laravel::Result<Page> {
    ensure_owner(&user, &project)?;

    Ok(inertia::render(
        "Projects/Edit",
        props! { project, environments => ENVIRONMENTS },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<ProjectChanges>,
) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    update!(project { ..input }).await?;

    inertia::flash("toast", "Project updated")?;

    Ok(redirect!(projects::show, &project))
}

pub async fn destroy(user: Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    project.delete().await?;

    inertia::flash("toast", "Project deleted")?;

    Ok(redirect!(projects::index))
}
