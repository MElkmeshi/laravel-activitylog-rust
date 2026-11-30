---
title: Using placeholders
weight: 4
---

Descriptions can contain `:subject.title`, `:causer.name` and `:properties.ip` placeholders.
Typed model builders supply serialized attributes. Explicit `ModelRef` identities supply
only `id` and `type`; use `subject_attributes` or `causer_attributes` to provide more data.

Dot paths support nested JSON and numeric array indexes. String and number values are
printed directly; boolean true becomes `1`, false becomes an empty string. Missing, null
and object values leave the token unchanged. A trailing sentence period is preserved.

Replacing an identity clears its earlier attributes. Selecting an anonymous causer removes
the default identity and its placeholder values. Placeholders resolve before hooks run.
