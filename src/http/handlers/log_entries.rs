use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::access::project_ids;
use crate::http::handlers::dashboard::{log_rows, project_names};
use crate::models::{LogEntry, Project, User};

#[laravel::query]
pub struct LogFilters {
    project: Option<i64>,
    level: Option<String>,
    q: Option<String>,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<LogFilters>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name.asc())
        .get()
        .await?;
    let names = project_names(&projects);

    let mut query = LogEntry::query().filter(LogEntry::project_id.is_in(project_ids(&user).await?));
    if let Some(project) = filters.project {
        query = query.filter(LogEntry::project_id.eq(project));
    }
    if let Some(level) = &filters.level {
        query = query.filter(LogEntry::level.eq(level.as_str()));
    }
    if let Some(term) = filters.q.as_deref().filter(|term| !term.is_empty()) {
        query = query.filter(LogEntry::message.like(format!("%{term}%")));
    }

    let page = query.order_by(LogEntry::occurred_at.desc()).paginate(25).await?;
    let mut value = serde_json::to_value(&page)?;
    value["data"] = json!(log_rows(page.items().to_vec(), &names));

    Ok(inertia::render(
        "Logs/Index",
        props! {
            logs => value,
            projects => projects.iter().map(|project| (project.id, project.name.clone())).collect::<Vec<_>>(),
            filters => json!({ "project": filters.project, "level": filters.level, "q": filters.q }),
        },
    ))
}
