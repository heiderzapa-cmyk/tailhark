use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("alert_rules", |table| {
            table.string("channel").default("webhook");
            table.string("email").nullable();
        })
        .await?;

    // Email rules have no webhook, so the column can no longer be required.
    tx.query("ALTER TABLE alert_rules ALTER COLUMN webhook_url DROP NOT NULL")
        .statement()
        .await?;

    Ok(())
}
