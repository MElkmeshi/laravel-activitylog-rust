---
title: Using placeholders
weight: 4
---

When logging an activity you may use placeholders that start with `:subject`, `:causer`, or `:properties`. These placeholders will be replaced with values from the given subject, causer, or properties.

Here's an example:

```rust
logger.activity(&mut database)
    .performed_on_model(&article)?
    .caused_by_model(&user)?
    .with_properties(serde_json::json!({"laravel": "awesome"}).as_object().unwrap().clone())
    .log("The subject name is :subject.name, the causer name is :causer.name and Laravel is :properties.laravel")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();
assert_eq!(last_activity.description,
    "The subject name is article name, the causer name is user name and Laravel is awesome");
```

The model methods supply the subject and causer attributes used by the placeholders.
