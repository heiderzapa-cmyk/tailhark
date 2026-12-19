use laravel::event::Event;

/// Published after a batch is stored, so open monitors refresh without polling.
#[derive(Event)]
#[event(broadcast(private = "monitor.{user_id}"))]
pub struct LogsIngested {
    pub user_id: u64,
    pub project_id: i64,
    pub count: usize,
    pub has_errors: bool,
}

#[derive(Event)]
#[event(broadcast(private = "monitor.{user_id}"))]
pub struct AlertFired {
    pub user_id: u64,
    pub project_id: i64,
    pub rule: String,
    pub count: i64,
}
