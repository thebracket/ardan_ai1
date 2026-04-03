---
name: rust-service-observability
description: Apply Rust service error-handling, logging, tracing, and OpenTelemetry rules. Use when defining module-local error types, mapping failures into user-visible responses, instrumenting async or database calls, or configuring `tracing` and `tracing_subscriber` in a Rust backend.
---

# Rust Service Observability

Use this skill whenever you touch service-level errors, response mapping, logging setup, spans, or telemetry export. Scope errors to the module that emits them, log implementation detail before returning sanitized user-facing failures, and apply the rules below verbatim.

## Error Handling

- Use `thiserror` to define custom error types.
- When mapping errors to our errors (with `map_err` or `inspect_err`), emit `tracing` errors or warnings. Do not use a helper - perform the tracing call in-place so that the logged line number/file remains relevant.
- Scope errors to the module that emits the error - no single error type.
- When emitting errors to users, avoid leaking implementation details to the end-user; ensure they are logged.

## Logging/Tracing

- Use `tracing` and `tracing_subscriber`
- Support `env_filter`
- Use a compact view, with file and line numbers reported.
- NORMAL operations are logged as `debug!` or `info!`. Only actual warnings and errors should use `warn!` or `error!`. For example, entering the wrong username and password is normal operation - an `info!` event. Failing to access the users database is an `error!`.
- Include `RUST_LOG` documentation in the environment variable decriptions.
- Wrap endpoints and calls that await (such as database calls) in observability spans.
- Include configuration for OpenTelemetry, and emit span data if OTEL is configured.
