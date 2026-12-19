use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::access::project_ids;
use crate::models::{AlertRule, AlertTriggered, LogEntry, Project, User};

const HOURS: i64 = 24;

#[laravel::query]
pub struct DashboardFilters {
    project: Option<i64>,
}

#[derive(Serialize)]
struct Stats {
    projects: u64,
    active_projects: u64,
    logs: u64,
    errors: u64,
    alerts: u64,
    enabled_rules: u64,
}

#[derive(Serialize, Default, Clone)]
pub struct Bucket {
    at: i64,
    info: u64,
    warning: u64,
    error: u64,
    critical: u64,
}

#[derive(Serialize)]
pub struct LogRow {
    id: i64,
    project_id: i64,
    project: String,
    level: String,
    message: String,
    occurred_at: Timestamp,
}

#[derive(Serialize)]
struct AlertRow {
    id: i64,
    rule: String,
    project: String,
    count: i64,
    status: String,
    triggered_at: Timestamp,
}

#[derive(Serialize)]
struct ProjectErrors {
    id: i64,
    name: String,
    errors: i64,
    logs: i64,
}

pub fn project_names(projects: &[Project]) -> HashMap<i64, String> {
    projects
        .iter()
        .map(|project| (project.id, project.name.clone()))
        .collect()
}

pub fn log_rows(entries: Vec<LogEntry>, names: &HashMap<i64, String>) -> Vec<LogRow> {
    entries
        .into_iter()
        .map(|entry| LogRow {
            id: entry.id,
            project_id: entry.project_id,
            project: names.get(&entry.project_id).cloned().unwrap_or_default(),
            level: entry.level,
            message: entry.message,
            occurred_at: entry.occurred_at,
        })
        .collect()
}

/// Rows per project for the entries newer than `since`, optionally only for some levels.
pub async fn counts_by_project(
    since: Timestamp,
    levels: Option<&[&str]>,
    project_ids: &[i64],
) -> laravel::Result<HashMap<i64, i64>> {
    let rows: Vec<(i64, i64)> = db::table("log_entries")
        .select(("project_id", col("*").count()))
        .filter(col("occurred_at").ge(since) & col("project_id").is_in(project_ids.to_vec()))
        .when_some(levels, |query, levels| {
            query.filter(col("level").is_in(levels.to_vec()))
        })
        .group_by(["project_id"])
        .get()
        .await?;

    Ok(rows.into_iter().collect())
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>, Query(filters): Query<DashboardFilters>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let since = laravel::now().minus(HOURS.hours()).timestamp();
    let ids = project_ids(&user).await?;
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name.asc())
        .get()
        .await?;
    let names = project_names(&projects);

    let logs_query = || {
        LogEntry::query()
            .filter(LogEntry::project_id.is_in(ids.clone()))
            .when_some(filters.project, |query, id| query.filter(LogEntry::project_id.eq(id)))
    };

    let logs = logs_query().filter(LogEntry::occurred_at.ge(since)).count().await?;
    let errors = logs_query()
        .filter(LogEntry::occurred_at.ge(since) & LogEntry::level.is_in(["error", "critical"]))
        .count()
        .await?;

    let alerts = AlertTriggered::query()
        .filter(AlertTriggered::triggered_at.ge(since) & AlertTriggered::project_id.is_in(ids.clone()))
        .when_some(filters.project, |query, id| {
            query.filter(AlertTriggered::project_id.eq(id))
        })
        .count()
        .await?;

    let stats = Stats {
        projects: projects.len() as u64,
        active_projects: projects.iter().filter(|project| project.is_active).count() as u64,
        logs,
        errors,
        alerts,
        enabled_rules: AlertRule::query()
            .filter(AlertRule::is_enabled.eq(true) & AlertRule::project_id.is_in(ids.clone()))
            .count()
            .await?,
    };

    let series = hourly_series(now, logs_query().filter(LogEntry::occurred_at.ge(since)).get().await?);

    let recent_logs = log_rows(
        logs_query()
            .order_by(LogEntry::occurred_at.desc())
            .limit(12)
            .get()
            .await?,
        &names,
    );

    let rules: HashMap<i64, String> = AlertRule::query()
        .filter(AlertRule::project_id.is_in(ids.clone()))
        .get()
        .await?
        .into_iter()
        .map(|rule| (rule.id, rule.name))
        .collect();
    let recent_alerts: Vec<AlertRow> = AlertTriggered::query()
        .filter(AlertTriggered::project_id.is_in(ids.clone()))
        .order_by(AlertTriggered::triggered_at.desc())
        .limit(6)
        .get()
        .await?
        .into_iter()
        .map(|alert| AlertRow {
            id: alert.id,
            rule: rules.get(&alert.alert_rule_id).cloned().unwrap_or_default(),
            project: names.get(&alert.project_id).cloned().unwrap_or_default(),
            count: alert.triggered_count,
            status: alert.status,
            triggered_at: alert.triggered_at,
        })
        .collect();

    let totals = counts_by_project(since, None, &ids).await?;
    let error_counts = counts_by_project(since, Some(&["error", "critical"]), &ids).await?;
    let mut top_projects: Vec<ProjectErrors> = projects
        .iter()
        .map(|project| ProjectErrors {
            id: project.id,
            name: project.name.clone(),
            errors: error_counts.get(&project.id).copied().unwrap_or(0),
            logs: totals.get(&project.id).copied().unwrap_or(0),
        })
        .collect();
    top_projects.sort_by(|a, b| b.errors.cmp(&a.errors).then(b.logs.cmp(&a.logs)));
    top_projects.truncate(5);

    let project_options: Vec<_> = projects
        .iter()
        .map(|project| (project.id, project.name.clone()))
        .collect();

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats,
            series,
            recent_logs,
            recent_alerts,
            top_projects,
            projects => project_options,
            selected_project => filters.project,
        },
    ))
}

pub fn hourly_series(now: Timestamp, entries: Vec<LogEntry>) -> Vec<Bucket> {
    let now_seconds = now.as_second();
    let base = now_seconds - now_seconds.rem_euclid(3600) - (HOURS - 1) * 3600;
    let mut buckets: Vec<Bucket> = (0..HOURS)
        .map(|hour| Bucket {
            at: base + hour * 3600,
            ..Bucket::default()
        })
        .collect();

    for entry in entries {
        let index = (entry.occurred_at.as_second() - base).div_euclid(3600);
        let Some(bucket) = usize::try_from(index).ok().and_then(|index| buckets.get_mut(index)) else {
            continue;
        };
        match entry.level.as_str() {
            "info" => bucket.info += 1,
            "warning" => bucket.warning += 1,
            "error" => bucket.error += 1,
            "critical" => bucket.critical += 1,
            _ => {}
        }
    }

    buckets
}
