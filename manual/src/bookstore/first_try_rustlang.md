# First Try - Rust Language

Now let's take a look at the Rust the LLM has created for us. The code is split across 10 files; that's a good thing, putting everything
into a single, large file isn't great.

## Environment Variables

The LLM has correctly deduced that environment variable configuration is desirable. It has implemented some environment variables
with defaults. It has constructed a pretty nice `config.rs` file, and introduced the following - undocumented - environment variables:

* `BIND_ADDRESS` - Self explanatory
* `DATABASE_URL` - Self explanatory
* `APP_ENV` - Apparently set to "development" (by default), empty in production.
* `JWT_SECRET` - Automatically set in development mode, must be set in production.
* `SECURE_COOKIES` - Apparently a Boolean, used as a parameter to the cookie jar.

> It's worth noting that our original prompt didn't mention *any* of this. It was all inferred by the LLM.

The lesson here is that we have to be even more specific. We might not be so lucky with what it generates next time:

* Configuration should be implemented in a `Config` structure.
* Use `dotenvy` and environment variables for configuration.

## Comments

A quick search for `//` reveals that there isn't a single comment in the Rust. Including RustDoc comments goes a long way to helping
with review - and now that we have a tool to take care of the tedious typing for us, there's no excuse for not including them.

Ideally, we want:

* Module-level comments: what does this bit of code DO?
* Function-level comments: what does this function do?
  - What are the function's inputs?
  - What are the function's outputs, including errors?
  - Can the function panic?
* Structure-level comments, noting what a structure *does*.

## Error Handling

We're lucky again that the LLM decided to use `thiserror` and implement proper error-handling. However, we should formalize this to be sure. The LLM also missed some of my preferred tricks:

* It is using `map_err` to translate errors, but missing the change to raise the errors via `tracing::warn!` and similar. This reduces observability.
* It is using the *same* error type, *everywhere*. `AppError` has become a "god type" - used everywhere. It isn't really adding anything.
* It is happily emitting detailed errors. That may be a security risk.

## Tracing and Diagnostics

The LLM has correctly picked the right standard: `tracing` and `tracing_subscriber`. However, it's worth standardizing on this. We should
mandate `tracing`, `tracing_subscriber` usage, with environment filters. We also want to use a compact view, with file name and line numbering - this makes tracking down errors *much* easier.

If you use OpenTelemetry, it would also be a good idea to specify the creation of spans and submission to OTel.

Let's look at our Rust language lessons, so far.

## Lessons Learned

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
