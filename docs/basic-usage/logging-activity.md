---
title: Logging activity
weight: 1
---

Run database calls inside an application context, such as a request, a job, or
`app.scope(async || { ... }).await`. Create an `ActivityLog` or resolve one from the container.

`logger.activity().log("Signed in").await?` inserts an activity and returns `Some(id)`.
Disabled, buffered and named-connection writes return `None`. For deferred writes, query
the saved activity after commit or flush rather than expecting an immediate ID.

Use `performed_on_model(&model)?` and `caused_by_model(&user)?` with native ORM models.
They derive the morph name and primary key from `Model::META`. They also make serialized
attributes available to placeholders such as `:subject.title` and `:causer.name`.
`on(ModelRef::new("article", 7))` and `by(ModelRef::new("user", "007"))` set an identity
without fetching attributes. `caused_by_anonymous()` clears the causer.

Attach JSON with `with_property(key, value)` or `with_properties(attributes)`.
`in_log("security")` selects a log; `use_log(None)` leaves it unnamed. `event("reviewed")`
sets an application event name. `created_at(timestamp)` overrides creation time.

Placeholders resolve string, number and boolean values from `subject`, `causer` and
`properties`. Dot paths can index nested JSON and arrays. Unresolved placeholders remain
unchanged. Replacing a subject or causer clears its previous placeholder attributes.

Read saved activities with `Activity::query()` or `logger.query(&ActivityQuery::default()).await?`.
`ActivityQuery` combines `in_log`, `for_subject`, `caused_by`, `for_event`, `limit` and `offset`
filters in SQL. It orders by activity ID. `in_log([])` matches nothing.

`activity.subject()` and `activity.causer()` return stored identities. Resolve a related
model with that model's native typed query; there is no dynamic model registry.

Use `tap` for one operation or `before_logging(Arc::new(callback))` for every operation
through that logger. Hooks receive an `ActivityDraft` and return `Result<()>`; a failure
stops the insert. Model hooks run before logger hooks, after placeholder substitution.
Add custom fields to `ActivityDraft.extra` after adding their columns with a native schema
migration. Read custom columns with your own model or the native query builder.
