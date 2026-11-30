---
title: Default causer for a logger
weight: 4
---

Create one logger for the request or job. Set `logger.default_causer(Some(reference))`
to attribute manual activities made through it, and `default_causer(None)` to clear it.
Clones share this state. Do not share a logger across independent requests.

Use `with_causer(Some(reference), future).await` for a scope that includes automatic
model observers. Nested scopes restore the enclosing actor on return, error or cancellation.
`with_causer(None, future)` forces anonymous attribution. Default causers resolve when
the activity is logged, not when its builder is created. An explicit `caused_by` or
`caused_by_anonymous` on a builder wins over the enclosing scope.
See [causer identity](causer-resolver.md) for request and worker integration.
