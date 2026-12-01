use serde_json::json;
use spatie_activitylog::{LogOptions, ModelRef, ModelSnapshot};

fn snapshot(value: serde_json::Value) -> ModelSnapshot {
    let attributes: spatie_activitylog::Attributes = serde_json::from_value(value).unwrap();
    ModelSnapshot {
        reference: ModelRef::new("article", 7),
        raw_attributes: attributes.clone(),
        attributes,
    }
}

// Ported from PHP Traits/DetectsChangesTest: swapping values and nullable booleans.
#[laravel::test]
fn dirty_values_are_compared_by_key_and_preserve_null_transitions() {
    let old = snapshot(json!({"first":"A", "second":"B", "enabled":false, "unchanged":3}));
    let new = snapshot(json!({"first":"B", "second":"A", "enabled":null, "unchanged":3}));
    let changes =
        LogOptions::defaults()
            .log_all()
            .log_only_dirty()
            .changes("updated", &new, Some(&old), &[]);
    assert_eq!(
        serde_json::Value::Object(changes),
        json!({
            "old":{"first":"A", "second":"B", "enabled":false},
            "attributes":{"first":"B", "second":"A", "enabled":null}
        })
    );
}

// Ported from PHP Traits/DetectsChangesTest: exclusions and nested/missing JSON attributes.
#[laravel::test]
fn wildcard_and_explicit_values_merge_while_global_and_model_exclusions_apply() {
    let new = snapshot(
        json!({"title":"Public", "password":"secret", "token":"hidden", "meta":{"nested":{"keep":2,"private":9}}}),
    );
    let changes = LogOptions::defaults()
        .log_all()
        .log_except(["password", "meta"])
        .log_only(["*", "meta->nested->keep", "meta->missing", "absent"])
        .changes("created", &new, None, &["token".into()]);
    assert_eq!(
        serde_json::Value::Object(changes),
        json!({
            "attributes":{"title":"Public", "meta":{"nested":{"keep":2}, "missing":null}, "absent":null}
        })
    );
}

// Ported from PHP Traits/LogsActivityTest: selecting raw instead of formatted attributes.
#[laravel::test]
fn raw_attributes_and_formatted_values_can_be_selected_independently() {
    let mut new = snapshot(json!({"title":"FORMATTED", "other":"Display"}));
    new.raw_attributes = json!({"title":"stored", "other":"raw"})
        .as_object()
        .unwrap()
        .clone();
    let changes = LogOptions::defaults()
        .log_all()
        .use_attribute_raw_values(["title"])
        .changes("deleted", &new, None, &[]);
    assert_eq!(
        serde_json::Value::Object(changes),
        json!({"old":{"title":"stored", "other":"Display"}})
    );
}
