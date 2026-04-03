---
name: rust-service-architecture
description: Create or refactor Rust workspace and service structure in this repository. Use when adding crates or services, reorganizing module boundaries, applying Hexagonal Architecture rules, defining configuration and environment-variable handling, documenting web-service APIs with `utoipa`, or setting SQL/SQLX migration conventions for a Rust backend.
---

# Rust Service Architecture

Use this skill when the task changes service boundaries, crate layout, configuration, or database-facing structure. Inspect the current workspace first, make the smallest coherent structural change, and use companion skills when the work also changes docs, observability, dependencies, tests, domain type modeling, concurrency, performance-sensitive implementation details, user-facing page design, session workflow/review process, endpoint verification, or user-interface verification.

## Workflow

1. Inspect the current crates, modules, routes, storage code, and callers before changing structure.
2. Decide whether the request changes workspace layout, service boundaries, module boundaries, configuration surface, or SQL/SQLX behavior.
3. Apply the rules below verbatim.
4. Update `LAYOUT.md` whenever crates are added, removed, or renamed.
5. Pair this skill with `rust-service-docs`, `rust-service-observability`, `rust-service-dependencies`, `rust-service-testing`, `rust-service-type-safety`, `rust-service-concurrency`, `rust-service-performance-style`, `rust-service-ui-design`, `rust-service-review-workflow`, `rust-service-endpoint-testing`, and `rust-service-ui-testing` when the change crosses those concerns.

## Architecture

- Create a Rust workspace.
  - The "parent" item should be a warning that you probably intended to run a named item.
  - Share dependencies as workspace dependencies when possible.
- Prefer many crates. Group similar functionality together.
  - For example, separating data-layer items into a crate and external API operations into a crate.
- Prefer slim `main.rs` and `lib.rs` files that perform setup and call into child modules.
- Group related items into `file.rs` and `file/thing.rs` style modules. Nesting is ok.
- Keep files and functions short.
- Executable crates should define a `main.rs` and a `lib.rs` IF they offer services. `lib.rs` should include implementations for calling the service externally.
- Always assume that web service designs MAY be extended in the future to include gRPC, NATS or other connection types. Design for code reuse.
- Follow the principles of Data-Driven Design and Hexagonal Architecture:
  - The domain core is pure business logic. Entities (structs) and ports (traits) with zero dependencies on actual storage such as sqlx or serde.
  - The application layer orchestrates domain logic, but does not contain business rules.
  - Infrastructure (adapters) provide concrete implementation.
  - Prefer compile-time dependency injection.
  - EVERY layer defines their own error types.
- Do Not Repeat Yourself. Any code that is duplicated more than twice should be combined, unless it is VERY small.
- Always remove dead code.

## API Documentation

- Use `utoipa` to create a swagger interface for web-service APIs.
- The swagger interface should document all exposed endpoints.
- If multiple versions of an API exist (e.g. `/v1/` `/v2/`) place the endpoint after the version (`/v1/api_docs/`).
- Pair web-service changes with `rust-service-endpoint-testing` at task completion.

## SQL/SQLX

- SQL migrations must be idempotent, running them twice must be safe (not fail or erase existing data).
- Do not insert any test API keys or logins as part of the migration unless explicitly instructed.
- If you do insert any explicit logins (such as a seed for an admin page), changing the password on first login must be required.
- Do not store secrets in source files, including database migrations.

## Configuration

- Configuration should be implemented in a `Config` structure.
- Configuration should read from environment variables.
- Support dotenvy

## Environment Variables

- ALL environment variables must be documented in README.md
- README.md MUST be kept uptodate with the required environment variables.
