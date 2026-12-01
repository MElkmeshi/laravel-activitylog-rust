# Record application activities and model changes

Log activities in your database, attach properties, and automatically record model changes. Query the log through application models or the activity query builder.

```rust
use spatie_activitylog::{Activity, ActivityLog};
# use laravel::{Application, testing::MakesConsoleRequests};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
# let app = Application::configure()
#     .for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite")
#     .with_env("DATABASE_URL", "sqlite::memory:")
#     .with_providers(|providers| { providers.add(spatie_activitylog::service_provider()); })
#     .create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
let logger = ActivityLog::default();
let id = logger.activity()
    .in_log("security")
    .with_property("ip", "127.0.0.1")
    .log("Signed in")
    .await?
    .unwrap();

let activity = Activity::find_or_fail(id).await?;
assert_eq!(activity.description, "Signed in");
# Ok(())
# }).await?;
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-activitylog-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-activitylog-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-activitylog-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-activitylog
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-activitylog-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
