use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alerts_triggered", |table| {
            table.id();
            table.foreign_id("alert_rule_id").constrained().cascade_on_delete();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.integer("triggered_count");
            table.string("status");
            table.timestamp("triggered_at");
            table.timestamps();
            table.index(["project_id", "triggered_at"]);
        })
        .await
}
