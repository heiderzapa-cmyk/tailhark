use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("stripe_customer_id").nullable();
            table.string("stripe_subscription_id").nullable();
            table.string("subscription_status").nullable();
            table.index(["stripe_customer_id"]);
        })
        .await
}
