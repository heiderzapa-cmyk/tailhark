//! The commercial plans. Limits and prices live here and nowhere else, so changing a plan is a
//! one-line edit. Prices are display values: nothing in the app charges anyone yet.

use laravel::db::{self, col};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::access::project_ids;
use crate::models::{Project, User};

#[derive(Serialize, Clone, Copy, Debug)]
pub struct Plan {
    pub key: &'static str,
    pub name: &'static str,
    /// Monthly price in USD, for display.
    pub price_usd: u32,
    /// `None` means unlimited.
    pub max_projects: Option<u32>,
    pub events_per_day: u64,
    pub retention_days: u32,
    pub channels: &'static [&'static str],
}

pub const PLANS: [Plan; 3] = [
    Plan {
        key: "free",
        name: "Free",
        price_usd: 0,
        max_projects: Some(1),
        events_per_day: 5_000,
        retention_days: 3,
        channels: &["email"],
    },
    Plan {
        key: "pro",
        name: "Pro",
        price_usd: 19,
        max_projects: Some(10),
        events_per_day: 200_000,
        retention_days: 30,
        channels: &["email", "slack", "webhook"],
    },
    Plan {
        key: "team",
        name: "Team",
        price_usd: 79,
        max_projects: None,
        events_per_day: 2_000_000,
        retention_days: 90,
        channels: &["email", "slack", "webhook"],
    },
];

pub fn find(key: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|plan| plan.key == key)
}

pub fn for_user(user: &User) -> &'static Plan {
    find(&user.plan).unwrap_or(&PLANS[0])
}

impl Plan {
    pub fn allows_channel(&self, channel: &str) -> bool {
        self.channels.contains(&channel)
    }

    pub fn allows_another_project(&self, current: u64) -> bool {
        self.max_projects.is_none_or(|max| current < u64::from(max))
    }
}

#[derive(Serialize)]
pub struct Usage {
    pub projects: u64,
    pub events_today: u64,
}

fn start_of_today() -> laravel::Result<Timestamp> {
    Ok(laravel::now().start_of_day()?.timestamp())
}

/// Events accepted today (UTC). Counted by arrival time, because `occurred_at` is client-supplied
/// and could be backdated to dodge the limit.
pub async fn events_today(user: &User) -> laravel::Result<u64> {
    let ids = project_ids(user).await?;
    let count: u64 = db::table("log_entries")
        .filter(col("project_id").is_in(ids) & col("created_at").ge(start_of_today()?))
        .count()
        .await?;

    Ok(count)
}

pub async fn usage(user: &User) -> laravel::Result<Usage> {
    Ok(Usage {
        projects: Project::query().filter(Project::user_id.eq(user.id)).count().await?,
        events_today: events_today(user).await?,
    })
}
