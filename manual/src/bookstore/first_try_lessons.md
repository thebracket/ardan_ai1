# First Try - Combined Lessons

Let's combine all of our lessons:

```
- SQL/SQLX
  - SQL migrations must be idempotent, running them twice must be safe (not fail or erase existing data).
  - Do not insert any test API keys or logins as part of the migration unless explicitly instructed.
  - If you do insert any explicit logins (such as a seed for an admin page), changing the password on first login must be required.
  - Do not store secrets in source files, including database migrations.
- Configuration
  - Configuration should be implemented in a `Config` structure.
  - Configuration should read from environment variables.
  - Support dotenvy
- Environment Variables
  - ALL environment variables must be documented in README.md
  - README.md MUST be kept uptodate with the required environment variables.
- Documentation
  - Compile with `#![deny(missing_docs)]`
  - Modules must always include a RustDoc header indicating what the module does.
  - Structures must always feature a RustDoc header stating what the type is used for. All fields must be annotated with RustDoc.
  - Functions must always feature a RustDoc header (minus example) clearly describing what the function does.
    - Functions must document their inputs and outputs. If a function can return errors, list the errors. If a function can panic, the documentation must state this fact.
  - After EVERY edit, ensure that the relevant RustDoc remains uptodate.
- Error Handling
  - Use `thiserror` to define custom error types.
  - When mapping errors to our errors (with `map_err` or `inspect_err`), emit `tracing` errors or warnings. Do not use a helper - perform the tracing call in-place so that the logged line number/file remains relevant.
  - Scope errors to the module that emits the error - no single error type.
  - When emitting errors to users, avoid leaking implementation details to the end-user; ensure they are logged.
- Logging/Tracing
  - Use `tracing` and `tracing_subscriber`
  - Support `env_filter`
  - Use a compact view, with file and line numbers reported.
  - NORMAL operations are logged as `debug!` or `info!`. Only actual warnings and errors should use `warn!` or `error!`. For example, entering the wrong username and password is normal operation - an `info!` event. Failing to access the users database is an `error!`.
  - Include `RUST_LOG` documentation in the environment variable decriptions.
  - Wrap endpoints and calls that await (such as database calls) in observability spans.
  - Include configuration for OpenTelemetry, and emit span data if OTEL is configured.
- Dependencies:
  - Prefer common dependencies listed on `blessed.rs`
  - Use `cargo update -n --verbose` to discover any outdated dependencies.
  - Use `cargo machete` to find any unused dependencies and remove them.
  - Use `cargo bloat` to identify features that are causing executable size bloat, and try to minimize feature flags.
  - Use `cargo audit` to look for CVEs. Unmaintained crates are acceptable, as are CVEs with no mitigation or in paths that the program does not use.
  - Use `cargo tree` to evaluate crate versions and try to normalize crate versions to minimize repeated crate inclusion.
- Tests
  - Use SQLX test fixtures when tests require database content. Do NOT include test keys in migrations!
  - Database functions should include unit tests in the module they are testing.
  - Tests can test the API functions. You can use [axum_test](https://docs.rs/axum-test/latest/axum_test/) if it helps.
  - It's ok for tests to overlap.
  - Tests must be idempotent, and not fail if run out of order or concurrently.
  - Creating mocks for tests is acceptable ONLY if there isn't a safe way to test using fixtures.
  - Include integration tests in the `tests` directory; unit tests live in the same file as the unit being tested.
- Defensive Function Design
  - Check every input's preconditions at the beginning of the function.
  - Prefer `let else` and clear error returns when checking preconditions.
  - Prefer pure functions when possible. The RustDoc for pure functions must state that they are pure.
  - If a function can be constified, do it.
  - The RustDoc for functions MUST document any side-effects.
- Build/Test Rules:
  - ALWAYS use `cargo check` to test compilation. The project MUST compile with no warnings.
  - ALWAYS use `cargo test` to ensure that unit tests are working.
  - ALWAYS use `cargo clippy` and apply changes to ensure idiomatic Rust.
```

That's a meaty list! (Don't worry, we'll talk about how to control your context window later).
