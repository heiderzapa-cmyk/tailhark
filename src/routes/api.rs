use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api::{account, alerts, logs as read_logs, projects, stats};
use crate::http::handlers::{logs, stripe_webhooks};
use crate::http::middleware::api_auth::verify_api_token;
use crate::http::middleware::ingest_auth::verify_ingest_key;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/ingest/logs", logs::store).middleware(verify_ingest_key);
    route.post("/webhooks/stripe", stripe_webhooks::store);

    route.middleware(verify_api_token).group(|route| {
        route.get("/v1/account", account::show);
        route.get("/v1/projects", projects::index);
        route.get("/v1/logs", read_logs::index);
        route.get("/v1/stats", stats::show);
        route.get("/v1/alerts", alerts::index);
    });
}
