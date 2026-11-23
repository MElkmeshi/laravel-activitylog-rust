use serde_json::json;
use spatie_activitylog::*;
use spatie_laravel_standin::database::SqliteDatabase;
use std::{cell::RefCell, rc::Rc, sync::Arc};

fn database() -> Result<SqliteDatabase> {
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration::default()])?;
    Ok(database)
}
fn rollback() -> Result<()> {
    Err(Error::Backend("rollback".into()))
}
fn descriptions(logger: &ActivityLog, database: &dyn Database) -> Result<Vec<String>> {
    Ok(logger
        .query(database, &ActivityQuery::default())?
        .into_iter()
        .map(|activity| activity.description)
        .collect())
}

#[test]
fn nested_rollback_discards_descendants_and_preserves_order_in_both_modes() -> Result<()> {
    for buffered in [false, true] {
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: buffered },
            ..Config::default()
        });
        let mut database = database()?;
        database.transaction(&mut |database| {
            logger.activity(database).log("first")?;
            database.transaction(&mut |database| {
                logger.activity(database).log("second")?;
                Ok(())
            })?;
            let failed = database.transaction(&mut |database| {
                logger.activity(database).log("discarded")?;
                database.transaction(&mut |database| {
                    logger.activity(database).log("descendant")?;
                    Ok(())
                })?;
                rollback()
            });
            assert!(failed.is_err());
            logger.activity(database).log("third")?;
            if buffered {
                assert_eq!(logger.pending_count(), 0);
            }
            Ok(())
        })?;
        assert_eq!(logger.pending_count(), if buffered { 3 } else { 0 });
        logger.flush(&mut database)?;
        assert_eq!(
            descriptions(&logger, &database)?,
            ["first", "second", "third"]
        );
        assert!(
            database
                .transaction(&mut |database| {
                    database.transaction(&mut |database| {
                        logger.activity(database).log("outer rollback")?;
                        Ok(())
                    })?;
                    rollback()
                })
                .is_err()
        );
        logger.flush(&mut database)?;
        assert_eq!(
            descriptions(&logger, &database)?,
            ["first", "second", "third"]
        );
    }
    Ok(())
}

#[test]
fn cross_connection_waits_for_subject_commit_and_freezes_hook_output() -> Result<()> {
    for buffered in [false, true] {
        let mut subject = database()?;
        let audit = Rc::new(RefCell::new(database()?));
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: buffered },
            ..Config::default()
        })
        .with_clock(|| 1000);
        logger.before_logging(Arc::new(|activity| {
            activity
                .properties
                .insert("source".into(), json!("request"));
            Ok(())
        }));
        for commit in [false, true] {
            let result = subject.transaction(&mut |subject| {
                let audit_target = audit.clone();
                let target_logger = logger.clone();
                let mut snapshot = logger
                    .activity(subject)
                    .on(ModelRef {
                        kind: "articles".into(),
                        id: 12.into(),
                    })
                    .log_after_commit("original", move |activity| {
                        target_logger
                            .activity(&mut *audit_target.borrow_mut())
                            .save_prepared(activity)
                    })?
                    .unwrap();
                assert_eq!(snapshot.id, None);
                snapshot.description = "mutated".into();
                snapshot.properties.clear();
                assert!(descriptions(&logger, &*audit.borrow())?.is_empty());
                assert_eq!(logger.pending_count(), 0);
                if commit { Ok(()) } else { rollback() }
            });
            assert_eq!(result.is_ok(), commit);
        }
        logger.flush(&mut *audit.borrow_mut())?;
        let rows = logger.query(&*audit.borrow(), &ActivityQuery::default())?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].description, "original");
        assert_eq!(rows[0].created_at, Some(1000));
        assert_eq!(rows[0].properties["source"], "request");
    }
    Ok(())
}

#[test]
fn failed_cross_database_save_cannot_undo_a_committed_subject() -> Result<()> {
    let mut subject = database()?;
    let logger = ActivityLog::default();
    let result = subject.transaction(&mut |subject| {
        logger.activity(subject).log("subject write")?;
        logger
            .activity(subject)
            .log_after_commit("audit write", |_| {
                Err(Error::Backend("audit offline".into()))
            })?;
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(descriptions(&logger, &subject)?, ["subject write"]);
    assert_eq!(subject.transaction_level(), 0);
    Ok(())
}

#[test]
fn buffer_is_atomic_retriable_and_handles_multiple_sql_parameter_chunks() -> Result<()> {
    let logger = ActivityLog::new(Config {
        buffer: BufferConfig { enabled: true },
        ..Config::default()
    });
    let mut database = SqliteDatabase::memory()?;
    for index in 0..230 {
        let activity = logger
            .activity(&mut database)
            .with_property("index", index)
            .log(format!("entry-{index}"))?
            .unwrap();
        assert_eq!(activity.id, None);
    }
    assert!(logger.flush(&mut database).is_err());
    assert_eq!(logger.pending_count(), 230);
    database.migrate(&[&ActivityMigration::default()])?;
    assert_eq!(logger.flush(&mut database)?, 230);
    assert_eq!(logger.flush(&mut database)?, 0);
    let rows = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(rows.len(), 230);
    assert_eq!(rows[229].properties["index"], 229);
    assert_eq!(rows[229].description, "entry-229");
    assert!(
        database
            .transaction(&mut |database| {
                logger.activity(database).log("discarded")?;
                assert!(logger.flush(database).is_err());
                rollback()
            })
            .is_err()
    );
    assert_eq!(logger.pending_count(), 0);
    Ok(())
}

#[test]
fn panic_rolls_back_and_drops_commit_callbacks() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::new(Config {
        buffer: BufferConfig { enabled: true },
        ..Config::default()
    });
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        database.transaction(&mut |database| {
            logger.activity(database).log("discarded")?;
            panic!("subject failed")
        })
    }));
    assert!(panic.is_err());
    assert_eq!(database.transaction_level(), 0);
    assert_eq!(logger.pending_count(), 0);
    logger.activity(&mut database).log("survived")?;
    logger.flush(&mut database)?;
    assert_eq!(descriptions(&logger, &database)?, ["survived"]);
    Ok(())
}

#[test]
fn buffer_restores_partial_writes_on_errors_and_panics_without_holding_its_lock() -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct InspectAndFail {
        logger: ActivityLog,
        attempt: AtomicUsize,
    }
    impl LogActivityAction for InspectAndFail {
        fn save_many(
            &self,
            database: &mut dyn Database,
            table: &str,
            activities: &[Activity],
        ) -> Result<()> {
            assert!(self.logger.is_enabled());
            DefaultLogAction.save_many(database, table, activities)?;
            match self.attempt.fetch_add(1, Ordering::SeqCst) {
                0 => Err(Error::Backend("after insert failure".into())),
                1 => panic!("after insert panic"),
                _ => Ok(()),
            }
        }
    }
    let mut logger = ActivityLog::new(Config {
        buffer: BufferConfig { enabled: true },
        ..Config::default()
    });
    logger.log_action = Arc::new(InspectAndFail {
        logger: logger.clone(),
        attempt: AtomicUsize::new(0),
    });
    let mut database = database()?;
    logger.activity(&mut database).log("first")?;
    logger.activity(&mut database).log("second")?;
    assert!(logger.flush(&mut database).is_err());
    assert_eq!(logger.pending_count(), 2);
    assert!(descriptions(&logger, &database)?.is_empty());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| logger.flush(&mut database)))
            .is_err()
    );
    assert_eq!(logger.pending_count(), 2);
    assert!(descriptions(&logger, &database)?.is_empty());
    assert_eq!(logger.flush(&mut database)?, 2);
    assert_eq!(descriptions(&logger, &database)?, ["first", "second"]);
    Ok(())
}
