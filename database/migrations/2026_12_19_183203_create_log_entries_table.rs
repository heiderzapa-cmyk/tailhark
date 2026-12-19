use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("log_entries", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("level");
            table.text("message");
            table.json("context").nullable();
            table.timestamp("occurred_at");
            table.timestamps();
            table.index(["project_id", "occurred_at"]);
            table.index(["level"]);
        })
        .await
}
