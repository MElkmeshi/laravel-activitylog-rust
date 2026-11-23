---
title: Define causer for runtime
weight: 4
---

In many cases you may want to set the causer for a block of code, for example inside jobs where there's no logged-in user. The scoped `ActivityLog` provides `with_causer()` and `default_causer()` for this.

## Scoped causer

Pass a callback as the second argument to `with_causer()` to scope the causer to that block. The previous causer is automatically restored afterwards:

```rust
logger.with_causer(Some(admin.clone()), || -> Result<()> {
    product.name = "New name".into();
    app.models::<Product>(&mut database).save(&mut product)?;
    // This activity will have admin as the causer.
    Ok(())
})?;

// The previous causer is restored here.
```

This works cleanly in jobs, CLI commands, seeders, and multi-guard setups.

## Global causer

Without a callback, `default_causer()` sets the causer for the rest of the request:

```rust
logger.default_causer(Some(admin.clone()));

product.name = "New name".into();
app.models::<Product>(&mut database).save(&mut product)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().causer, Some(admin));
```

Call `default_causer(None)` to clear the override and return to normal authentication.
