use laravel::{Application, db, testing::MakesConsoleRequests};
use spatie_activitylog::*;

// Regression reported by MElkmeshi in #13.
#[tokio::test]
async fn an_existing_activity_log_table_is_used_without_package_migrations() -> laravel::Result<()>
{
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(service_provider().without_migrations());
        })
        .booted(|_| async {
            db::connection("sqlite")?
                .schema()
                .create("activity_log", |table| {
                    table.id();
                    table.string("log_name").nullable().index();
                    table.text("description");
                    table.string("subject_type").nullable();
                    table.string("subject_id").nullable();
                    table.string("event").nullable();
                    table.string("causer_type").nullable();
                    table.string("causer_id").nullable();
                    table.json("attribute_changes");
                    table.json("properties");
                    table.timestamps();
                })
                .await?;
            Ok(())
        })
        .create();
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    app.scope(async || {
        assert_eq!(db::table("migrations").count().await?, 0);
        app.resolve::<ActivityLog>()
            .await
            .activity()
            .log("existing")
            .await?;
        assert_eq!(
            Activity::query().first().await?.unwrap().description,
            "existing"
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("activitylog:clean --days=365")
        .await
        .assert_successful();
    Ok(())
}
