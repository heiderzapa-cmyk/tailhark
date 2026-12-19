use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::access::ensure_owner;
use crate::http::handlers::projects;
use crate::http::ingest::{generate_api_key, hash_api_key};
use crate::models::{Project, User};

/// Replaces the project's API key; the previous key stops working immediately.
pub async fn store(user: Authenticated<User>, mut project: Project) -> laravel::Result<Redirect> {
    ensure_owner(&user, &project)?;
    let api_key = generate_api_key();

    update!(project {
        api_key_hash: hash_api_key(&api_key)
    })
    .await?;

    inertia::flash("api_key", api_key)?;
    inertia::flash("toast", "API key regenerated")?;

    Ok(redirect!(projects::show, &project))
}
