use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_log", |table| {
            table.id();
            table.string("log_name").nullable().index();
            table.text("description");
            table.string("subject_type").nullable();
            table.string("subject_id").nullable();
            table.string("causer_type").nullable();
            table.string("causer_id").nullable();
            table.string("event").nullable();
            table.json("attribute_changes");
            table.json("properties");
            table.timestamps();
            table.index(["subject_type", "subject_id"]);
            table.index(["causer_type", "causer_id"]);
            table.index(["created_at"]);
        })
        .await
}
