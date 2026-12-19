use laravel::inertia::{self, Page, props};

use crate::plans::PLANS;

pub async fn show() -> Page {
    inertia::render("Welcome", props! { plans => PLANS })
}
