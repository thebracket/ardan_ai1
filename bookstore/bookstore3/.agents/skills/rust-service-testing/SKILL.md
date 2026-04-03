---
name: rust-service-testing
description: Apply Rust service testing and build-verification rules. Use when writing or updating unit and integration tests, setting up SQLX fixtures, validating idempotent database tests, or finishing a Rust service change with `cargo check`, `cargo test`, and `cargo clippy`.
---

# Rust Service Testing

Use this skill when implementation work needs test coverage or release gates. Keep tests idempotent, use fixtures instead of unsafe seeds, and finish by applying the verification rules below verbatim. Pair this skill with `rust-service-review-workflow` so Beck reviews test coverage during large sessions and before session completion. Pair web-service changes with `rust-service-endpoint-testing` and user-interface changes with `rust-service-ui-testing`.

## Tests

- Use SQLX test fixtures when tests require database content. Do NOT include test keys in migrations!
- Database functions should include unit tests in the module they are testing.
- Tests can test the API functions. You can use [axum_test](https://docs.rs/axum-test/latest/axum_test/) if it helps.
- It's ok for tests to overlap.
- Tests must be idempotent, and not fail if run out of order or concurrently.
- Creating mocks for tests is acceptable ONLY if there isn't a safe way to test using fixtures.
- Include integration tests in the `tests` directory; unit tests live in the same file as the unit being tested.

## Build/Test Rules:

- ALWAYS use `cargo check` to test compilation. The project MUST compile with no warnings.
- ALWAYS use `cargo test` to ensure that unit tests are working.
- ALWAYS use `cargo clippy` and apply changes to ensure idiomatic Rust.
