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
Automatic observers resolve their own transient logger; they do not inherit another
logger's causer. Use a model hook or an explicitly registered native listener when your
application needs request-specific attribution on model events.
