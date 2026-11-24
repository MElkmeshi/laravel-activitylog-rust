# Log activity inside your Laravel app

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-activitylog-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-activitylog-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

The `spatie-activitylog` package provides easy to use functions to log the activities of the users of your app. It can also automatically log model events. All activity will be stored in the `activity_log` table.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-activitylog.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-activitylog)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.89 or newer. This package is not published to crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-activitylog = { path = "../laravel-activitylog-rust" }
```

See [installation and setup](docs/installation-and-setup.md).

## Usage

Here's a little demo of how you can use it:

```rust
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
```

You can retrieve all activity using `ActivityQuery`.

```rust
let activities = logger.query(&database, &ActivityQuery::default())?;
```

Here's a more advanced example:

```rust
logger.activity(&mut database)
    .performed_on(an_eloquent_model.clone())
    .caused_by(user.clone())?
    .with_properties(serde_json::json!({"customProperty": "customValue"}).as_object().unwrap().clone())
    .log("Look, I logged something")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_logged_activity = activities.last().unwrap();

assert_eq!(last_logged_activity.subject, Some(an_eloquent_model));
assert_eq!(last_logged_activity.causer, Some(user));
assert_eq!(last_logged_activity.get_property("customProperty"), Some(&serde_json::json!("customValue")));
assert_eq!(last_logged_activity.description, "Look, I logged something");
```

Here's an example on [event logging](docs/advanced-usage/logging-model-events.md).

```rust
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
```

Calling `activity.attribute_changes` will return this map:

```json
{
    "attributes": { "name": "updated name", "text": "Lorem" },
    "old": { "name": "original name", "text": "Lorem" }
}
```

Start with [installation](docs/installation-and-setup.md), [logging activity](docs/basic-usage/logging-activity.md) or [logging model events](docs/advanced-usage/logging-model-events.md). See the [compatibility guide](PARITY.md) for differences from the PHP API.

## Testing

Run `./scripts/check` for formatting, strict Clippy, tests, executable documentation and dependency auditing. See [all quality checks](docs/testing.md).

The `framework/` directory contains the integration contracts and local test runtime. Both are included as path dependencies, so a fresh clone builds without a sibling checkout. Install `cargo-audit` with `cargo install cargo-audit --locked` before running the checks.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-activitylog-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
