---
title: Causer Resolver
weight: 11
---

The causer resolver handles resolving who caused an activity. The service provider registers it on the scoped logger, once per request.

For most use cases, use `with_causer` or `default_causer` instead of replacing the resolver:

```rust
# use spatie_activitylog::{ActivityLog, ModelRef};
# let logger = ActivityLog::default();
# let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.with_causer(Some(admin.clone()), || {
    // All activities here will have admin as causer.
});

logger.default_causer(Some(admin));
```

## Advanced usage

If you need lower-level control, register a custom resolution callback:

```rust
use std::sync::Arc;
use spatie_activitylog::{ActivityLog, Causer, ModelRef};
# let logger = ActivityLog::default();

logger.resolve_using(Arc::new(|input, _guard| {
    match input {
        Some(Causer::Model(model)) => Ok(Some(model.clone())),
        _ => Ok(Some(ModelRef { kind: "user".into(), id: 1.into() })),
    }
}));
# assert_eq!(logger.resolve_causer(None).unwrap().unwrap().id, 1.into());
```

`default_causer` takes priority over `resolve_using` and explicit causer arguments. Use `caused_by_anonymous` on an activity to bypass all causer defaults.

## Methods

### resolve

Use `resolve_causer(input)` to resolve an optional `Causer::Model` or `Causer::Id`. With no input, it resolves the authenticated user.

### resolveUsing

Use `resolve_using(callback)` to replace resolution. The callback receives the input and configured guard and returns `Result<Option<ModelRef>>`.

### setCauser

Use `default_causer(Some(model))` to set an override. Pass `None` to clear it.

### withCauser

Use `with_causer(Some(model), callback)` to set an override for a block and restore the previous causer afterwards.
