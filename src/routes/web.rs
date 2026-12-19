use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    alert_rules, api_tokens, billing, billing_checkout, billing_portal, dashboard, docs, integration_tests,
    integrations, log_entries, project_api_keys, projects, registrations, sessions, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/docs", docs::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/dashboard", dashboard::show);
        route.get("/logs", log_entries::index);

        route.get("/billing", billing::show);
        route.post("/billing/checkout/{plan}", billing_checkout::store);
        route.post("/billing/portal", billing_portal::store);
        route.get("/settings/tokens", api_tokens::index);
        route.post("/settings/tokens", api_tokens::store);
        route.delete("/settings/tokens/{api_token}", api_tokens::destroy);

        route.get("/projects", projects::index);
        route.get("/projects/create", projects::create);
        route.post("/projects", projects::store);
        route.get("/projects/{project}", projects::show);
        route.get("/projects/{project}/edit", projects::edit);
        route.put("/projects/{project}", projects::update);
        route.delete("/projects/{project}", projects::destroy);
        route.post("/projects/{project}/api-key", project_api_keys::store);

        route.get("/integrations", integrations::index);
        route.post("/integrations", integrations::store);
        route.put("/integrations/{integration}", integrations::update);
        route.delete("/integrations/{integration}", integrations::destroy);
        route.post("/integrations/{integration}/test", integration_tests::store);

        route.post("/projects/{project}/alert-rules", alert_rules::store);
        route.put("/projects/{project}/alert-rules/{alert_rule}", alert_rules::update);
        route.delete("/projects/{project}/alert-rules/{alert_rule}", alert_rules::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
