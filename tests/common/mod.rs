#![allow(dead_code)]

use laravel::{
    Application, db,
    model::{model, update},
    queue::{Queueable, job},
    testing::MakesConsoleRequests,
};
use serde_json::Value;
use spatie_activitylog::*;

#[model(morph = "article")]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub other: String,
    #[serde(skip)]
    pub secret: String,
    pub meta: Value,
}
impl ActivityModel for Article {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["title", "meta->tracked"])
            .log_only_dirty()
            .dont_log_empty_changes()
    }
    fn before_activity_logged(&self, activity: &mut ActivityDraft, event: &str) -> Result<()> {
        activity.properties.insert("hook".into(), event.into());
        Ok(())
    }
}

#[model(morph = "document")]
pub struct Document {
    pub id: uuid::Uuid,
    pub title: String,
}
impl ActivityModel for Document {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_all()
    }
}

#[model(morph = "code")]
pub struct Code {
    pub id: String,
    pub title: String,
}
impl ActivityModel for Code {}

#[derive(Queueable)]
pub struct RenameArticle {
    pub id: i64,
}

#[job(tries = 1)]
impl RenameArticle {
    async fn handle(self) -> laravel::Result<()> {
        let mut article = Article::find_or_fail(self.id).await?;
        update!(article {
            title: "From worker"
        })
        .await?;
        Ok(())
    }
}

pub async fn app() -> laravel::Result<(tempfile::TempDir, Application)> {
    app_env("local").await
}

pub async fn app_env(environment: &str) -> laravel::Result<(tempfile::TempDir, Application)> {
    let directory = tempfile::tempdir()?;
    let audit_url = format!(
        "sqlite://{}?mode=rwc",
        directory.path().join("audit.sqlite").display()
    );
    let app = laravel::Application::configure()
        .for_testing(directory.path())
        // Testing otherwise substitutes the sync queue, which would not test a worker.
        .with_env("APP_ENV", environment)
        .with_env("DB_CONNECTION", "sqlite")
        .with_env(
            "DATABASE_URL",
            format!(
                "sqlite://{}?mode=rwc",
                directory.path().join("app.sqlite").display()
            ),
        )
        .with_env("QUEUE_CONNECTION", "database")
        .with_config(move |config, _| {
            config.database.add_connection(
                "audit",
                laravel::config::database::ConnectionConfig::new(audit_url),
            );
        })
        .with_providers(|providers| {
            providers.add(ActivitylogServiceProvider);
        })
        .with_migrations(db::migrations!("tests/migrations"))
        .with_events(|events, _| {
            ActivitylogServiceProvider::observe::<Article>(events);
            ActivitylogServiceProvider::observe::<Document>(events);
            ActivitylogServiceProvider::observe::<Code>(events);
        })
        .create();
    app.boot().await?;
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    Ok((directory, app))
}
