use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alert_rules", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("level");
            table.integer("threshold_count");
            table.integer("window_minutes");
            table.string("webhook_url");
            table.boolean("is_enabled").default(true);
            table.timestamps();
            table.index(["project_id", "is_enabled"]);
        })
        .await
}
