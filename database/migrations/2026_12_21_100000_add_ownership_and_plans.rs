use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("plan").default("free");
        })
        .await?;

    let steps = [
        (
            "projects",
            "UPDATE projects SET user_id = (SELECT MIN(id) FROM users) WHERE user_id IS NULL",
            "ALTER TABLE projects ALTER COLUMN user_id SET NOT NULL",
        ),
        (
            "integrations",
            "UPDATE integrations SET user_id = (SELECT MIN(id) FROM users) WHERE user_id IS NULL",
            "ALTER TABLE integrations ALTER COLUMN user_id SET NOT NULL",
        ),
    ];

    for (name, backfill, require) in steps {
        tx.schema()
            .alter(name, |table| {
                table
                    .foreign_id("user_id")
                    .nullable()
                    .references("users")
                    .cascade_on_delete();
                table.index(["user_id"]);
            })
            .await?;

        // Everything created before accounts owned data goes to the oldest user. If rows exist but
        // there is no user, the NOT NULL step fails loudly instead of silently dropping them.
        tx.query(backfill).statement().await?;
        tx.query(require).statement().await?;
    }

    Ok(())
}
