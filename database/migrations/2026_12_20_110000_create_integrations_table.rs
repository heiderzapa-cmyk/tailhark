use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("integrations", |table| {
            table.id();
            table.string("name");
            table.string("channel");
            table.string("webhook_url").nullable();
            table.string("email").nullable();
            table.boolean("is_enabled").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("alert_rules", |table| {
            table
                .foreign_id("integration_id")
                .nullable()
                .references("integrations")
                .null_on_delete();
        })
        .await
}
