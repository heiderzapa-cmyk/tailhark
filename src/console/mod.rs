mod inspire;
mod prune_logs;
mod set_admin;
mod set_plan;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("logs:prune").daily();
}
