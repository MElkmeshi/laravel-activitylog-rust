---
title: Causer identity
weight: 11
---

There is no implicit authentication resolver. The framework authenticates a concrete user
type through an actual request. Pass that model to `caused_by_model(&user)?` or supply
`ModelRef::of(&user)`. For jobs, persist the actor's identity in the job payload and use it
when logging. The package does not simulate authentication through a model registry.

`default_causer(Some(reference))` affects manual activities from that logger and its clones.
`default_causer(None)` clears it. `caused_by_anonymous()` overrides a default on one builder.
Automatic observers resolve their own transient logger. Use
`with_causer(Some(ModelRef::of(&user)), future).await` to attribute their events as well.
`with_causer(None, future)` is an explicit anonymous scope. Scopes nest, restore on errors
and cancellation, and do not change unrelated concurrent futures. Explicit builder causers
take precedence. The default actor is resolved at `log`, or before `tap` so the hook can
inspect and replace it. Pass job actors in the job payload; scopes do not cross queue boundaries.
