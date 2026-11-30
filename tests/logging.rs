mod common;

use laravel::{db, model::create};
use serde_json::json;
use spatie_activitylog::*;
use std::sync::Arc;

#[tokio::test]
async fn fluent_logging_round_trips_properties_identity_and_sql_filters() -> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        let subject = create!(common::Code { id: "007", title: "Article" }).await?;
        let causer = create!(common::Document { title: "Editor" }).await?;
        let logger = ActivityLog::default();
        let id = logger.activity().performed_on_model(&subject)?.caused_by_model(&causer)?
            .in_log("security").event("reviewed").with_property("nested", json!({"list":[{"name":"first"}]}))
            .log(":causer.title reviewed :subject.title, :properties.nested.list.0.name. :unknown.value").await?.unwrap();
        logger.activity().in_log("other").log("other").await?;
        logger.activity().on(ModelRef::new("code", "008")).in_log("security").event("reviewed").log("wrong subject").await?;
        let rows = logger.query(&ActivityQuery::default().in_log(["security"]).for_subject(ModelRef::of(&subject)).caused_by(ModelRef::of(&causer)).for_event("reviewed")).await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, id);
        assert_eq!(rows[0].description, "Editor reviewed Article, first. :unknown.value");
        assert_eq!(rows[0].get_property("nested.list.0.name"), Some(&json!("first")));
        assert_eq!(rows[0].causer(), Some(ModelRef::of(&causer)));
        assert!(logger.query(&ActivityQuery::default().in_log(Vec::<String>::new())).await?.is_empty());
        assert_eq!(logger.query(&ActivityQuery::default().in_log(["security", "other"]).offset(1).limit(1)).await?[0].description, "other");
        Ok(())
    }).await
}

#[tokio::test]
async fn replacing_identities_discards_attributes_and_anonymous_overrides_default_causer()
-> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::default();
        logger.default_causer(Some(ModelRef::new("user", 7)));
        logger
            .activity()
            .on(ModelRef::new("article", 1))
            .subject_attributes(json!({"title":"private"}).as_object().unwrap().clone())
            .on(ModelRef::new("article", 2))
            .caused_by_anonymous()
            .log(":subject.id :subject.title :causer.id")
            .await?;
        let row = Activity::query().first().await?.unwrap();
        assert_eq!(row.description, "2 :subject.title :causer.id");
        assert_eq!(row.causer(), None);
        logger.disable_logging();
        assert_eq!(logger.activity().log("ignored").await?, None);
        logger.enable_logging();
        logger.activity().log("next").await?;
        assert_eq!(
            Activity::query()
                .order_by(Activity::id.desc())
                .first()
                .await?
                .unwrap()
                .causer(),
            Some(ModelRef::new("user", 7))
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn hooks_custom_columns_and_reserved_fields_use_real_schema() -> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        db::default_connection()?
            .schema()
            .alter("activity_log", |t| {
                t.string("batch_uuid").nullable();
            })
            .await?;
        let logger = ActivityLog::default();
        logger.before_logging(Arc::new(|activity| {
            activity.properties.insert("redacted".into(), json!(true));
            activity.extra.insert("batch_uuid".into(), json!("batch-1"));
            Ok(())
        }));
        logger.activity().log("hook").await?;
        assert_eq!(
            Activity::query().first().await?.unwrap().properties["redacted"],
            true
        );
        let batches = db::table("activity_log")
            .pluck::<String>("batch_uuid")
            .await?;
        assert_eq!(batches, ["batch-1"]);
        logger.clear_before_logging_callbacks();
        assert!(
            logger
                .activity()
                .tap(|activity| {
                    activity
                        .extra
                        .insert("description".into(), json!("override"));
                    Ok(())
                })?
                .log("invalid")
                .await
                .is_err()
        );
        assert_eq!(Activity::query().count().await?, 1);
        Ok(())
    })
    .await
}
