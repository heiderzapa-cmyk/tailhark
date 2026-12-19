use laravel::console::{Console, command};
use laravel::db::{self, col};
use laravel::prelude::*;

use crate::models::{Project, User};
use crate::plans::PLANS;

/// Delete logs older than each account's plan retention.
#[command("logs:prune")]
async fn prune_logs(console: &mut Console) -> laravel::Result<()> {
    let mut deleted = 0;

    for plan in PLANS {
        let cutoff = laravel::now().minus(i64::from(plan.retention_days).days()).timestamp();
        let owners: Vec<u64> = User::query()
            .filter(User::plan.eq(plan.key))
            .get()
            .await?
            .into_iter()
            .map(|user| user.id)
            .collect();
        if owners.is_empty() {
            continue;
        }

        let projects: Vec<i64> = Project::query()
            .filter(Project::user_id.is_in(owners))
            .get()
            .await?
            .into_iter()
            .map(|project| project.id)
            .collect();
        if projects.is_empty() {
            continue;
        }

        deleted += db::table("log_entries")
            .filter(col("project_id").is_in(projects) & col("occurred_at").lt(cutoff))
            .delete()
            .await?;
    }

    console.line(format!("Pruned {deleted} log entries"));

    Ok(())
}
