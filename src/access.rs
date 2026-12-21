use crate::models::{Integration, Project, User};

/// A record that belongs to exactly one account.
pub trait Owned {
    fn owner_id(&self) -> u64;
}

impl Owned for Project {
    fn owner_id(&self) -> u64 {
        self.user_id
    }
}

impl Owned for Integration {
    fn owner_id(&self) -> u64 {
        self.user_id
    }
}

/// Someone else's record answers 404, so its existence is not revealed.
pub fn ensure_owner(user: &User, record: &impl Owned) -> laravel::Result<()> {
    laravel::abort_unless(record.owner_id() == user.id, 404)
}

/// Administrators can look at any record, but only owners can change it.
pub fn ensure_can_view(user: &User, record: &impl Owned) -> laravel::Result<()> {
    laravel::abort_unless(user.is_admin || record.owner_id() == user.id, 404)
}

/// The user's project ids. Never empty, so `IN (...)` stays valid SQL and simply matches nothing.
pub async fn project_ids(user: &User) -> laravel::Result<Vec<i64>> {
    let mut ids: Vec<i64> = Project::query()
        .filter(Project::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|project| project.id)
        .collect();

    if ids.is_empty() {
        ids.push(0);
    }

    Ok(ids)
}
