mod common;

use laravel::{db, model::create};
use serde_json::json;
use spatie_activitylog::*;

#[tokio::test]
async fn native_model_and_manual_logs_roll_back_with_outer_transactions_and_savepoints()
-> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::default();
        let result: laravel::Result<()> = db::transaction(async |_| {
            create!(common::Article {
                title: "rollback",
                other: "",
                secret: "",
                meta: json!({})
            })
            .await?;
            logger.activity().log("manual rollback").await?;
            assert_eq!(Activity::query().count().await?, 2);
            Err(laravel::Error::msg("rollback"))
        })
        .await;
        assert!(result.is_err());
        assert_eq!(common::Article::query().count().await?, 0);
        assert_eq!(Activity::query().count().await?, 0);
        db::transaction(async |_| {
            logger.activity().log("outer").await?;
            let nested: laravel::Result<()> = db::transaction(async |_| {
                logger.activity().log("savepoint").await?;
                Err(laravel::Error::msg("savepoint rollback"))
            })
            .await;
            assert!(nested.is_err());
            Ok(())
        })
        .await?;
        let rows = Activity::all().await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].description, "outer");
        Ok(())
    })
    .await
}

#[tokio::test]
async fn buffered_logs_follow_commits_and_failed_flush_is_atomic_and_retryable()
-> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: true },
            ..Config::default()
        });
        let rollback: laravel::Result<()> = db::transaction(async |_| {
            logger.activity().log("discard").await?;
            assert_eq!(logger.pending_count(), 0);
            Err(laravel::Error::msg("rollback"))
        })
        .await;
        assert!(rollback.is_err());
        assert_eq!(logger.pending_count(), 0);
        db::transaction(async |_| {
            logger.activity().log("committed").await?;
            Ok(())
        })
        .await?;
        assert_eq!(logger.pending_count(), 1);
        logger
            .activity()
            .tap(|a| {
                a.extra.insert("batch_uuid".into(), json!("batch"));
                Ok(())
            })?
            .log("needs column")
            .await?;
        assert!(logger.flush().await.is_err());
        assert_eq!(logger.pending_count(), 2);
        assert_eq!(Activity::query().count().await?, 0);
        db::default_connection()?
            .schema()
            .alter("activity_log", |t| {
                t.string("batch_uuid").nullable();
            })
            .await?;
        assert_eq!(logger.flush().await?, 2);
        assert_eq!(logger.flush().await?, 0);
        let rows = Activity::query().order_by(Activity::id).get().await?;
        assert_eq!(
            rows.iter()
                .map(|r| r.description.as_str())
                .collect::<Vec<_>>(),
            ["committed", "needs column"]
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn flushing_inside_a_transaction_waits_for_commit_and_survives_rollback()
-> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: true },
            ..Config::default()
        });
        logger.activity().log("pending").await?;
        let rollback: laravel::Result<()> = db::transaction(async |_| {
            assert_eq!(logger.flush().await?, 0);
            Err(laravel::Error::msg("rollback"))
        })
        .await;
        assert!(rollback.is_err());
        assert_eq!(logger.pending_count(), 1);
        assert_eq!(Activity::query().count().await?, 0);
        db::transaction(async |_| {
            logger.flush().await?;
            Ok(())
        })
        .await?;
        assert_eq!(logger.pending_count(), 0);
        assert_eq!(Activity::query().count().await?, 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn separate_audit_database_waits_for_commit_and_buffer_flush_is_atomic() -> laravel::Result<()>
{
    use laravel::testing::MakesConsoleRequests;

    let (_dir, app) = common::app().await?;
    app.command("migrate --database=audit --force --no-interaction")
        .await
        .assert_successful();
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::new(Config {
            database_connection: Some("audit".into()),
            ..Config::default()
        });
        let rollback: laravel::Result<()> = db::transaction(async |_| {
            logger.activity().log("discard").await?;
            assert!(logger.query(&ActivityQuery::default()).await?.is_empty());
            Err(laravel::Error::msg("rollback"))
        })
        .await;
        assert!(rollback.is_err());
        assert!(logger.query(&ActivityQuery::default()).await?.is_empty());
        db::transaction(async |_| {
            logger.activity().log("committed").await?;
            assert!(logger.query(&ActivityQuery::default()).await?.is_empty());
            Ok(())
        })
        .await?;
        assert_eq!(
            logger.query(&ActivityQuery::default()).await?[0].description,
            "committed"
        );
        assert_eq!(Activity::query().count().await?, 0);

        let buffered = ActivityLog::new(Config {
            database_connection: Some("audit".into()),
            buffer: BufferConfig { enabled: true },
            ..Config::default()
        });
        buffered.activity().log("first in batch").await?;
        buffered
            .activity()
            .tap(|draft| {
                draft.extra.insert("missing".into(), json!("value"));
                Ok(())
            })?
            .log("bad column")
            .await?;
        assert!(buffered.flush().await.is_err());
        assert_eq!(buffered.pending_count(), 2);
        assert_eq!(logger.query(&ActivityQuery::default()).await?.len(), 1);
        db::connection("audit")?
            .schema()
            .alter("activity_log", |t| {
                t.string("missing").nullable();
            })
            .await?;
        assert_eq!(buffered.flush().await?, 2);
        assert_eq!(logger.query(&ActivityQuery::default()).await?.len(), 3);
        Ok(())
    })
    .await
}
