# Second Try

So let's combine our original prompt (with the items that Codex queries in the planning stage added), our architecture and all of our rules.
It's a rather large prompt!

```markdown
# Bookstore Service

Create a service to manage the back-end of a bookstore. Include an admin page for editing the stored data.

## Platform

Use: Rust, Axum, Tokio and SQLx. For the database, use SQLite. Include SQLX migrations.
Create a Dockerfile (minimize size).
Include a Docker Compose file for local local execution.

## Database

Table: books
id (bigint, primary key)
title (string)
sub-title (string)
description (text)
isbn (text)

Table: authors
id (bigint, primary key)
name (string)

Table: book_authors
book_id (reference books)
author_id (references authors)

Table: tags
id (bigint, primary key)
tag (string, lowercase, single word)

Table: book_tags
book_id (references books)
tag_id (references tags)

Table: api_keys
key (UUID, primary key)

Table: admins
id (bigint, primary key)
username (string, unique)
password_hash (string)

## Rust Service

The Rust service should expose the following endpoints. They require that a `Bearer: key` be set, matching an entry in `api_keys`:
- `/books` (get) - list all books (a summary of id, title, author and tags only)
- `/books/{id}` (get) - get a book (a combined record with author and tags).
- `/books` (post) - create a book.
- `/books` (put) - update a book.
- `/books/{id}` (delete) - delete a book.
- `/authors` (get) - list all authors.
- `/authors/{id}` (get) - get an author.
- `/authors` (post) - create an author.
- `/authors` (put) - update an author.
- `/authors/{id}` (delete) - delete an author.
- `/books_by_author/{author_id}` - get all books by an author.
- `/books_by_author` (post) - create an author association
- `/books_by_author/{author_id}/{book_id}` (delete) - remove an author association
- `/books_by_tag/{tag}` - list books that match a tag
- `/books_by_tag` (post) - create a tag association
- `/books_by_tag/{author_id}/{tag_id}` (delete) - delete a tag association

The service should also expose an admin website with the root `/admin`.
- The admin site is server-side rendered.
- Access to the `admin` site requires that you are logged in with a user from the `admins` table.
- Use a JWT for access control. Store it in a browser-only cookie.
- In the migrations, seed `admin` with a login {username: `test`, password: `test`}.
- Create CRUD editors for books, authors and admin users. Do not let admins delete themselves.
- Require that the admin change their password on the first use of the pre-seeded table.
- On the books page, allow association and dissociation with authors and tags.
```

We'll also create an `AGENTS.md` file with our new rules:

```markdown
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

We're using AGENTS.md (CLAUDE.md if you are using Claude Code) because it is automatically injected, and will survive beyond prompt/plan changes.

150 or more lines of prompt (we'll talk about that soon) for a simple web service. Let's fire up Codex in `plan` mode and see how it goes (we're working in the `bookstore/bookstore2` directory now).

![](./book2q1.png)
![](./book2q2.png)

And nicely, it asked to clarify the seeded admin password:

![](./book2q3.png)
