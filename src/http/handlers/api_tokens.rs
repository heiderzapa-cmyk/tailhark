use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::api_tokens;
use crate::http::ingest::{generate_api_token, hash_api_key};
use crate::models::{ApiToken, User};

#[laravel::input(fills = ApiToken)]
#[validate(authenticated)]
pub struct NewApiToken {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Settings/Tokens", props! { tokens }))
}

/// The raw token is flashed once, because only its hash is stored.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewApiToken>) -> laravel::Result<Redirect> {
    let token = generate_api_token();

    create!(ApiToken {
        user_id: user.id,
        token_hash: hash_api_key(&token),
        ..input
    })
    .await?;

    inertia::flash("api_token", token)?;
    inertia::flash("toast", "Token created")?;

    Ok(redirect!(api_tokens::index))
}

pub async fn destroy(user: Authenticated<User>, token: ApiToken) -> laravel::Result<Redirect> {
    laravel::abort_unless(token.user_id == user.id, 404)?;

    token.delete().await?;

    inertia::flash("toast", "Token revoked")?;

    Ok(redirect!(api_tokens::index))
}
