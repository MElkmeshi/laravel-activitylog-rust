use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |t| {
            t.id();
            t.string("title");
            t.string("other");
            t.string("secret");
            t.json("meta");
        })
        .await?;
    tx.schema()
        .create("documents", |t| {
            t.uuid("id").primary();
            t.string("title");
        })
        .await?;
    tx.schema()
        .create("codes", |t| {
            t.string("id").primary();
            t.string("title");
        })
        .await?;
    queue_tables::migrate(tx).await
}

mod queue_tables {
    laravel::queue::tables!();
}
