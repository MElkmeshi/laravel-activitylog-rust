---
title: Default causer for a logger
weight: 4
---

Create one logger for the request or job. Set `logger.default_causer(Some(reference))`
to attribute manual activities made through it, and `default_causer(None)` to clear it.
Clones share this state. Do not share a logger across independent requests.

The provider resolves a fresh logger each time, so this is not a global override of
automatic model observers. There is no stand-in `with_causer` scope or auth guard registry.
See [causer identity](causer-resolver.md) for request and worker integration.
