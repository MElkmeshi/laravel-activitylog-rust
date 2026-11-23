---
title: Causer Resolver
weight: 11
---

The `CauserResolver` callback handles resolving who caused an activity. It is registered on `ActivityLog`, a scoped binding (per request) in the container.

For most use cases, you should use `ActivityLog` instead of interacting with `CauserResolver` directly:

```rust
logger.with_causer(Some(admin.clone()), || {
    // All activities here will have admin as causer.
});

logger.default_causer(Some(admin));
```

## Advanced usage

If you need lower-level control, resolve `ActivityLog` from the container:

```rust
use std::sync::Arc;
use spatie_activitylog::{ActivityLog, Database, ModelRef};
use spatie_laravel_contracts::{Runtime, resolve};
use spatie_laravel_standin::database::SqliteDatabase;
let logger = resolve::<ActivityLog>(app.container())?;

logger.resolve_using(Arc::new(move |_subject, _guard| {
    let database = SqliteDatabase::open(&path)?;
    let user = database.find_keyed("users", &1.into())?;
    user.map(|user| Ok(ModelRef {
        kind: "user".into(),
        id: serde_json::from_value(user["id"].clone())?,
    })).transpose()
}));
```

**Note:** `default_causer()` takes priority over `resolve_using()`. Use `caused_by_anonymous()` on an activity to bypass all causer defaults.

## Methods

### resolve

```rust
let causer = logger.resolve_causer(None)?;
```

### resolveUsing

```rust
logger.resolve_using(Arc::new(|subject, _guard| {
    Ok(match subject {
        Some(Causer::Model(model)) => Some(model.clone()),
        _ => None,
    })
}));
```

### setCauser

```rust
logger.default_causer(Some(causer));
logger.default_causer(None);
```

### withCauser

```rust
logger.with_causer(Some(causer), || {
    // ...
});
```
