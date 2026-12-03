mod common;

use laravel::{db, model::create};
use serde_json::json;
use spatie_activitylog::*;

// Matches the create_activity_log_table migration stub of spatie/laravel-activitylog v5.
async fn use_php_activity_log_table() -> laravel::Result<()> {
    let connection = db::connection("sqlite")?;
    connection.schema().drop("activity_log").await?;
    connection
        .schema()
        .create("activity_log", |table| {
            table.id();
            table.string("log_name").nullable().index();
            table.text("description");
            table.nullable_morphs("subject");
            table.string("event").nullable();
            table.nullable_morphs("causer");
            table.json("attribute_changes").nullable();
            table.json("properties").nullable();
            table.timestamps();
        })
        .await
}

#[tokio::test]
async fn integer_morph_keys_from_the_php_schema_round_trip() -> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        use_php_activity_log_table().await?;
        let article = create!(common::Article {
            title: "Integer",
            other: "",
            secret: "",
            meta: json!({})
        })
        .await?;
        let logger = ActivityLog::default();
        logger
            .activity()
            .performed_on_model(&article)?
            .caused_by(ModelRef::new("user", 42))
            .log("reviewed")
            .await?;
        let rows = logger
            .query(
                &ActivityQuery::default()
                    .for_model(&article)
                    .caused_by(ModelRef::new("user", 42)),
            )
            .await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].subject(), Some(ModelRef::of(&article)));
        assert_eq!(rows[0].causer(), Some(ModelRef::new("user", 42)));
        assert_eq!(
            rows[0].subject_id.as_deref(),
            Some(article.id.to_string().as_str())
        );
        let all = Activity::query().order_by(Activity::id).get().await?;
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].causer_id, None);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn existing_php_rows_preserve_large_integer_keys() -> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        use_php_activity_log_table().await?;
        db::table("activity_log")
            .insert(db::values! {
                description: "Written by PHP",
                subject_type: "article",
                subject_id: 9_007_199_254_740_993_i64,
                causer_type: "user",
                causer_id: 4_294_967_297_i64,
                properties: "[]",
                attribute_changes: "[]",
                created_at: "2026-12-01 12:00:00",
                updated_at: "2026-12-01 12:00:00",
            })
            .await?;
        let rows = ActivityLog::default()
            .query(
                &ActivityQuery::default()
                    .for_subject(ModelRef::new("article", "9007199254740993"))
                    .caused_by(ModelRef::new("user", "4294967297")),
            )
            .await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].subject_id.as_deref(), Some("9007199254740993"));
        assert_eq!(rows[0].causer_id.as_deref(), Some("4294967297"));
        assert_eq!(rows[0].properties, json!([]));
        assert_eq!(rows[0].attribute_changes, json!([]));
        Ok(())
    })
    .await
}

#[tokio::test]
async fn empty_properties_and_changes_are_stored_as_php_writes_them() -> laravel::Result<()> {
    let (_dir, app) = common::app().await?;
    app.scope(async || -> laravel::Result<()> {
        ActivityLog::default().activity().log("plain").await?;
        let stored = db::table("activity_log")
            .select(["properties", "attribute_changes"])
            .get::<(String, String)>()
            .await?;
        assert_eq!(stored, [("[]".to_owned(), "[]".to_owned())]);
        let activity = Activity::query().first().await?.unwrap();
        assert_eq!(activity.properties, json!([]));
        assert_eq!(activity.get_property("missing"), None);
        Ok(())
    })
    .await
}
