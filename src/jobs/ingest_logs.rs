use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::events::LogsIngested;
use crate::http::ingest::{LogEventInput, LogLevel};
use crate::jobs::EvaluateAlertRules;
use crate::models::{LogEntry, Project};

#[derive(Queueable)]
pub struct IngestLogsJob {
    pub project_id: i64,
    pub batch_id: String,
    pub events: Vec<LogEventInput>,
}

#[job]
impl IngestLogsJob {
    async fn handle(self) -> laravel::Result<()> {
        // The project may have been deleted while the batch waited in the queue.
        let Some(project) = Project::find(self.project_id).await? else {
            return Ok(());
        };

        let has_errors = self
            .events
            .iter()
            .any(|event| matches!(event.level, LogLevel::Error | LogLevel::Critical));

        let count = self.events.len();

        for event in self.events {
            let occurred_at = event.occurred_at.unwrap_or_else(|| laravel::now().timestamp());

            create!(LogEntry {
                project_id: self.project_id,
                level: event.level.as_str(),
                message: event.message,
                context: event.context,
                occurred_at: occurred_at,
            })
            .await?;
        }

        // Alerts first, so the monitor refresh below already includes a fired alert.
        if has_errors {
            EvaluateAlertRules {
                project_id: self.project_id,
            }
            .dispatch()
            .await?;
        }

        LogsIngested {
            user_id: project.user_id,
            project_id: self.project_id,
            count,
            has_errors,
        }
        .dispatch()
        .await?;

        Ok(())
    }
}
