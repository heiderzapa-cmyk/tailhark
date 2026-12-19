use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.string("api_key_hash");
            table.string("environment");
            table.timestamps();
            table.index(["slug"]);
        })
        .await
}
