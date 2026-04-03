# Bookstore Service

Create a service to manage the back-end of a bookstore. Include an admin page for editing the stored data.

## Platform

Use: Rust, Axum, Tokio and SQLx. For the database, use SQLite. Include SQLx migrations.

- Use a real Rust workspace from the start, but keep it minimal with one binary crate for the Axum service and one library crate for shared domain/data-access logic.
- Serve both the JSON API and the server-rendered `/admin` site from the same Axum binary.
- Place JSON API routes under `/v1`, while leaving `/admin` and `/healthz` unversioned.
- Publish a versioned OpenAPI definition for the JSON API using `utoipa`, with routes such as `/v1/openapi.json` and a versioned API docs UI path.
- Expose the versioned OpenAPI JSON and API docs UI publicly without requiring an API key or admin login.
- Expose a simple unauthenticated `/healthz` endpoint, but do not add a broader public operational surface in the initial version.
- Make `/healthz` verify database connectivity in addition to process liveness.
- Start with an empty bookstore except for the required bootstrap admin account; do not add sample catalog data in the initial version.
- Create a Dockerfile and minimize image size.
- Create a Docker Compose file for local execution.
- Implement book/detail/list and admin list queries to avoid N+1 query patterns for related authors and tags by keeping related-data loading to bounded query counts rather than per-row follow-up queries.

## Database

Table: books
- `id` (bigint, primary key, database-generated)
- `title` (string, required, non-empty after trimming whitespace)
- `subtitle` (string, optional)
- `description` (text, optional)
- `isbn` (text, optional, not unique)

Table: authors
- `id` (bigint, primary key, database-generated)
- `name` (string, stored in a readable display form)
- `normalized_name` (string, unique, used for case-insensitive/whitespace-normalized matching and lookup)

Table: book_authors
- `book_id` (references `books`)
- `author_id` (references `authors`)
- Foreign keys must be enforced.
- The pair (`book_id`, `author_id`) must be unique.
- Dependent rows must cascade-delete when the parent book or author is deleted.

Table: tags
- `id` (bigint, primary key, database-generated)
- `tag` (string, unique normalized value, lowercase, single word)

Table: book_tags
- `book_id` (references `books`)
- `tag_id` (references `tags`)
- Foreign keys must be enforced.
- The pair (`book_id`, `tag_id`) must be unique.
- Dependent rows must cascade-delete when the parent book or tag is deleted.

Table: api_keys
- `id` (internal primary key)
- `label` (human-readable label)
- `key_prefix` (short display prefix)
- `key_hash` or verifier (persisted instead of the raw bearer secret)
- `created_at`
- `last_used_at`
- `revoked_at`
- `created_by_admin_id` (references `admins`)
- Generate a strong opaque random bearer secret for one-time display in the admin UI; never store the full secret in the database.

Table: admins
- `id` (bigint, primary key, database-generated)
- `username` (string, display form)
- `normalized_username` (string, unique, used for case-insensitive uniqueness and login)
- `password_hash` (Argon2id)
- `must_change_password` (boolean)
- Per-user revocation state sufficient to invalidate all existing admin sessions when that admin changes their password

Table: audit_log
- `id` (primary key)
- `acting_admin_id` (references `admins`)
- `action_type`
- `target_entity_type`
- `target_entity_id` (nullable when not applicable)
- `created_at`
- `metadata` (small structured payload)
- Never store raw secrets such as passwords, JWTs, or full API keys in audit metadata.

Database and data rules:
- Use database-generated integer primary keys for books, authors, tags, and admins; do not allow callers to supply primary key values.
- Normalize tags on write, enforce uniqueness on the normalized tag value, and reject tags that are not lowercase single-word values.
- Automatically delete tags when they no longer have any associated books.
- Require every persisted book to have at least one associated author.
- Reject author deletions or book-author dissociations that would leave any existing book with zero associated authors.
- When inline book writes submit author names, reuse an existing author record on exact normalized-name match instead of always creating a new author row.
- Match submitted author names case-insensitively after trimming and whitespace normalization, while preserving a readable display form for stored names.
- Enforce uniqueness on a normalized author-name key so case/whitespace variants of the same author name cannot be stored as separate author records.
- If an author rename would collide with another existing normalized author name, return `409 Conflict` rather than implicitly merging author records and their associations.
- Enforce explicit maximum lengths on user-supplied text fields in v1. Exact numeric limits remain to be finalized in a short follow-up pass before implementation begins.

## Rust Service

The Rust service should expose the JSON API and the admin website from the same Axum process.

### JSON API

Authentication and general contract:
- JSON API routes require the standard `Authorization: Bearer <token>` header.
- API-key authentication is completely separate from admin JWT-cookie authentication; admin login does not grant implicit access to API-key-protected JSON endpoints.
- All API keys grant the same full access to the JSON API for now; do not introduce scoped keys in the initial version.
- Use a consistent structured JSON error response shape rather than ad hoc endpoint-specific or plain-text error bodies.
- Include field-level validation error details in structured error responses so clients can identify which input failed and why.
- Use conventional JSON API success codes: `201 Created` for successful creates, `200 OK` for successful updates, and `204 No Content` for successful deletes.
- Successful JSON API create operations should return the created resource in the response body.
- Successful JSON API update operations should return the full updated resource in the response body.
- Detail, update, and delete operations for missing books, authors, admins, API keys, and tags should consistently return `404 Not Found`.
- Do not introduce human-readable slugs in v1; use numeric IDs for books, authors, and admins, and normalized tag text only for tag routes.

Endpoints:
- `GET /v1/books` lists books in a paginated response envelope. Each item is a summary containing at least `id`, `title`, `authors`, and `tags`.
- `GET /v1/books/{id}` returns a single book as a combined record with its authors and tags.
- `POST /v1/books` creates a book and may create or attach author/tag relationships inline.
- `PUT /v1/books/{id}` fully replaces a book. Submitted scalar fields and submitted author/tag associations become the complete new state of the book.
- `DELETE /v1/books/{id}` deletes a book.
- `GET /v1/authors` lists authors in a paginated response envelope.
- `GET /v1/authors/{id}` returns author data only; related books are fetched separately.
- `POST /v1/authors` creates an author and should return `409 Conflict` when the normalized author name already exists.
- `PUT /v1/authors/{id}` updates an author and should return `409 Conflict` if the rename would collide with another existing normalized author name.
- `DELETE /v1/authors/{id}` deletes an author only when doing so would not leave any book without an author.
- `GET /v1/authors/{author_id}/books` returns the books for an existing author.
- `POST /v1/books/{book_id}/authors/{author_id}` creates a book/author association.
- `DELETE /v1/books/{book_id}/authors/{author_id}` removes a book/author association when doing so would not violate the at-least-one-author invariant.
- `GET /v1/tags` lists currently used tags.
- `GET /v1/tags/{tag}/books` returns the books for an existing tag.
- `POST /v1/books/{book_id}/tags/{tag}` creates a book/tag association.
- `DELETE /v1/books/{book_id}/tags/{tag}` deletes a book/tag association.

Book request and response rules:
- `POST /v1/books` and `PUT /v1/books/{id}` should accept author associations and tag associations inline so a book and its relationships can be created or updated atomically; separate association endpoints remain available for targeted edits.
- Book create/update requests should accept a mixed `authors` array containing either existing-author references by ID or new/existing-author references by name.
- If a book write references a non-existent author by ID, return `404 Not Found`.
- Inline book create/update requests may auto-create authors from submitted author names rather than requiring only pre-existing author IDs.
- Inline book writes silently reuse an existing matching author only in the book-write convenience flow; standalone `POST /v1/authors` still returns `409 Conflict` on duplicates.
- Inline book create/update requests should accept raw tag strings, normalize them, and create or reuse tag records automatically.
- Reject book write payloads that include the same author more than once, whether duplicated by ID, by repeated name, or by a mixed ID/name reference to the same normalized author.
- Reject book write payloads that include duplicate tags after normalization rather than silently deduplicating them.
- Book titles must be non-empty after trimming whitespace.
- `subtitle` and `description` are optional fields rather than required fields on every book record.
- ISBN values may be missing and are not unique.
- Author order is not modeled as meaningful data in v1.

List, search, ordering, and pagination rules:
- Paginate API list endpoints from the start rather than returning unbounded full collections.
- Use simple `page` and `per_page` pagination semantics rather than cursor-based pagination.
- Use `per_page = 25` as the default page size.
- Enforce a maximum `per_page` value of `100`.
- Reject invalid pagination parameters such as `page < 1` or `per_page > 100` with structured validation errors instead of silently clamping them.
- Paginated JSON list endpoints should return a response envelope containing `items` plus pagination metadata.
- Include an exact `total` item count in paginated JSON list responses.
- Define stable default sort orders: books by title ascending, authors by name ascending, and tags by normalized tag value ascending.
- Expose basic search/filtering on JSON API list endpoints.
- `GET /v1/books` must support a case-insensitive contains-match search across title, subtitle, ISBN, and associated author names.
- `GET /v1/authors` must support a case-insensitive contains-match search over author names.
- Keep admin search semantics aligned with the JSON API rather than introducing separate fuzzy or admin-only matching rules.

Related-resource and payload details:
- Use resource-oriented read routes such as `GET /v1/authors/{author_id}/books` and `GET /v1/tags/{tag}/books` instead of legacy `books_by_*` endpoints.
- `GET /v1/authors/{id}/books` and `GET /v1/tags/{tag}/books` should return `404 Not Found` when the parent author or tag does not exist.
- When the parent author or tag exists but has zero matching books, return `200 OK` with an empty paginated `items` list.
- Represent authors as arrays in both book summary and book detail responses, since books may have multiple associated authors.
- Represent related authors in JSON responses as objects containing at least `id` and `name`, rather than as bare name strings.
- Represent tags in book API payloads as arrays of normalized tag strings rather than internal tag IDs.
- Return authors within book responses sorted by author name ascending and tags sorted alphabetically.
- `GET /v1/tags` should return tag objects containing the normalized tag value and associated `book_count`, rather than bare strings.

### Admin Website

The service should also expose an admin website with the root `/admin`.

- The admin site is server-side rendered.
- Implement the admin site with dedicated SSR handlers that call shared service/domain code directly, rather than routing admin actions through the public JSON API.
- Access to the admin site requires login with a user from the `admins` table.
- Use JWTs for access control and store them in browser-only cookies.
- Keep admin authentication as JWTs stored in browser-only cookies, with per-user revocation checks backed by database state rather than a separate server-side session store.
- Invalidate all existing admin sessions for a user immediately when that admin changes their password.
- Use a fixed expiration for admin JWT sessions rather than a sliding-expiration model.
- Set the fixed admin JWT session lifetime to 8 hours.
- Issue a persistent admin auth cookie that remains valid for the fixed 8-hour session lifetime rather than a browser-session-only cookie.
- Use `SameSite=Lax` for the admin authentication cookie.
- Assume HTTPS in production and set admin authentication cookies as `Secure` there, while allowing relaxed non-`Secure` cookies for local development/testing without TLS.
- Protect cookie-authenticated admin form submissions and mutations with explicit CSRF defenses rather than relying only on cookie attributes.
- Implement admin CSRF protection with a stateless double-submit token pattern rather than introducing a server-side session store just for CSRF state.
- Build the server-rendered admin site with Bootstrap 5.
- On validation failure, re-render the same page with inline field errors using Bootstrap validation display patterns while preserving submitted non-password values.
- Server-rendered admin mutations should use normal HTML form `POST` submissions to dedicated admin routes rather than method overrides to mimic JSON API verbs.
- On successful admin form submissions, use Post/Redirect/Get rather than rendering success directly from the `POST` response.
- Use one-time flash messages after successful PRG redirects for admin actions such as create, update, delete, password change, and API key generation/revocation.
- Provide an explicit logout action via a CSRF-protected `POST /admin/logout` route that clears the admin auth cookie immediately.
- Add basic throttling/rate limiting for repeated failed admin login attempts.
- After 5 failed login attempts within 15 minutes, impose a 15-minute lockout.

Admin capabilities and UI scope:
- Create CRUD editors for books, authors, admin users, and API keys.
- Do not let admins delete themselves.
- Prevent deletion of the last remaining admin account.
- Use a single undifferentiated admin role for now; any admin may manage books, authors, admin users, and API keys.
- Manage tags only indirectly through book editing and book/tag association flows rather than through a standalone tag CRUD admin screen.
- On the books page, allow association and dissociation with authors and tags.
- Include a read-only audit log page in the admin site, with pagination and search sufficient for operators to inspect recorded admin actions.
- Include basic search/filter inputs on admin list pages from the first version rather than shipping only pagination and sorting.
- Admin list views should paginate from the start.
- Use stable default sort orders for admin list views, with admins sorted by username ascending and audit-log entries by newest first.

Admin user lifecycle:
- Treat admin usernames case-insensitively for uniqueness and login by using a normalized lookup key.
- Replacement and admin-set passwords must be at least 12 characters and contain at least one uppercase letter plus at least one symbol or digit.
- Add an explicit `must_change_password` boolean on admin records rather than inferring first-use password rotation from seeded state or a specific stored hash.
- When an admin creates another admin, they set a temporary password and the new admin is forced to change it on first login.
- After successful login for an admin flagged with `must_change_password`, immediately redirect them to a mandatory password-change page and block access to the rest of `/admin` until the change is completed.
- After a forced password change succeeds, keep the admin logged in by issuing a fresh JWT and redirect them into the admin UI.
- Store admin passwords using Argon2id.

Bootstrap admin behavior:
- Ensure the initial admin account exists in all environments, but source its initial password from an environment variable when the admin account does not yet exist.
- Source the bootstrap admin username from configuration rather than hard-coding a fixed published username.
- Keep the forced password-change requirement for the bootstrap admin and do not publish a universal default password.
- If no admin account exists and the required bootstrap admin password environment variable is missing, service startup must fail hard rather than inventing a fallback password.
- Honor bootstrap admin username/password configuration only when no admin account exists yet; later startups must not mutate an existing admin from environment variables.

### API Keys and Auditability

- Add API key management to the admin site so keys can be created, rotated, revoked, and inspected operationally rather than existing only through migrations.
- Generate strong opaque random bearer secrets for API keys rather than UUID-shaped tokens.
- Persist only a verifier/hash plus supporting metadata in the database rather than storing raw bearer keys.
- Include operational metadata for each key, including a human label, short key prefix, `created_at`, `last_used_at`, `revoked_at`, and the creating admin identity.
- Display a newly generated API key exactly once at creation time and never allow the full secret to be retrieved again from the admin UI.
- Rotating a key means revoking the old key and minting a brand-new key record, not replacing the secret in place on an existing record.
- Update `last_used_at` when an API key is used successfully.
- Add an append-only audit log for sensitive admin actions such as admin creation/deletion, password changes, and API key creation/revocation.
- Record all admin-initiated mutations, including book, author, admin-user, tag-association, and API-key changes, not only narrowly security-sensitive operations.

# Implementation

Use these rules during every Rust step below:
- Keep `bookstore-server/src/main.rs` and both `lib.rs` files thin.
- Add RustDoc to every public module, struct, field, and function, and keep `#![deny(missing_docs)]` enabled.
- Give each module its own `thiserror` error type and log implementation details with `tracing` before returning sanitized user-facing errors.
- Use newtypes for IDs instead of bare `i64` in domain and service code.
- Update `README.md` whenever env vars change, and update `LAYOUT.md` whenever crates or top-level directories change.
- Do not suppress warnings or Clippy lints to make checks pass.

## Phase 0: Freeze Implementation Decisions

[ ] Freeze The Workspace Shape
    Write down that v1 uses exactly two crates, `crates/bookstore-server` and `crates/bookstore-core`, even though the architecture skill often prefers more crates. Also list the top-level directories that this plan will create: `crates/`, `migrations/`, `templates/`, `static/`, and `scripts/`.
    VERIFICATION: 1) The two crate names are written exactly once in this section. 2) The top-level directories are listed. 3) No later step invents a third crate without first changing the plan.

[ ] Freeze Exact Validation Limits
    Choose explicit numeric maximum lengths for every user-supplied text field before writing validation code. At minimum, choose limits for book `title`, `subtitle`, `description`, `isbn`, author `name`, admin `username`, API key `label`, list-search text, and audit-log filter text.
    VERIFICATION: 1) Every field named above has a concrete number. 2) The limits are recorded in one place. 3) No field still says "to be finalized".

[ ] Freeze The Public API Docs Paths
    Record the exact public OpenAPI routes now so later code and tests do not drift. Keep the JSON at `/v1/openapi.json` and choose one exact docs UI route, such as `/v1/api-docs`, and reuse that exact string everywhere.
    VERIFICATION: 1) `/v1/openapi.json` is written in this section. 2) The docs UI path is written in this section. 3) Later steps refer to the same docs UI path.

[ ] Freeze The Admin Session Revocation Design
    Decide that admin-session revocation uses an integer `session_version` column on `admins`. Every admin JWT must carry this version, and any password change must increment the stored version so old cookies stop working immediately.
    VERIFICATION: 1) The revocation field name is explicit. 2) The plan says JWTs include it. 3) The plan says password changes update it.

[ ] Freeze The Audit Metadata Format
    Decide that `audit_log.metadata` is JSON stored as SQLite `TEXT`, and that it may only contain safe identifying values such as ids, usernames, labels, prefixes, and changed field names. Explicitly forbid raw passwords, JWTs, and full API keys in this JSON.
    VERIFICATION: 1) The storage format is written as JSON text. 2) Safe metadata examples are listed. 3) Secret values are explicitly forbidden.

[ ] Freeze The Login-Throttling Design
    Decide that failed-login tracking starts as in-memory state inside the Axum process, protected by `Arc<parking_lot::Mutex<...>>`. Key the tracker by normalized username, store failure timestamps, and apply a 15-minute lockout after 5 failures in a 15-minute window.
    VERIFICATION: 1) The storage choice is written explicitly. 2) The lockout rule is written explicitly. 3) The plan does not leave rate limiting as a vague future note.

[ ] Freeze The Server-Side Rendering Approach
    Decide that the admin UI uses `askama` templates stored under `templates/admin/`, with shared CSS and other assets under `static/`. This gives the junior developer one fixed place for layouts, partials, and page templates.
    VERIFICATION: 1) The template engine is named. 2) The template directory is named. 3) The static asset directory is named.

## Phase 1: Build The Workspace Skeleton

[ ] Create `README.md`
    Add a root `README.md` with headings for project overview, local development, environment variables, Docker usage, and testing. Do this first because the architecture skill requires environment variables to be documented as soon as they exist.
    VERIFICATION: 1) `README.md` exists. 2) It contains an `Environment Variables` heading. 3) A new contributor can tell where setup instructions will live.

[ ] Create `LAYOUT.md`
    Add a root `LAYOUT.md` that describes the workspace root, both crates, and the planned top-level directories. Keep the descriptions short and concrete so someone can find the right code area without opening every file.
    VERIFICATION: 1) `LAYOUT.md` exists. 2) It lists both crates. 3) It lists the main top-level directories from the frozen workspace shape.

[ ] Replace The Root Manifest With A Workspace Manifest
    Edit the root `Cargo.toml` so it becomes a workspace manifest instead of a single-package manifest. Add `[workspace]`, list `crates/bookstore-server` and `crates/bookstore-core` as members, and add `[workspace.dependencies]` so shared crate versions can be managed in one place.
    VERIFICATION: 1) Root `Cargo.toml` contains a `[workspace]` section. 2) Both crates are listed as members. 3) `cargo metadata` can run from the repository root.

[ ] Create The Top-Level Directory Skeleton
    Create `crates/`, `migrations/`, `templates/admin/`, `static/css/`, and `scripts/`. Only create the directories in this step; do not start filling them with feature code yet.
    VERIFICATION: 1) Each directory exists. 2) The directory names match the frozen workspace shape exactly. 3) `LAYOUT.md` mentions the same directories.

[ ] Create The `bookstore-core` Crate
    Create `crates/bookstore-core/Cargo.toml` and `crates/bookstore-core/src/lib.rs`. Put `#![deny(missing_docs)]` in `lib.rs`, add a crate-level RustDoc header, and keep the file small enough that it only declares modules.
    VERIFICATION: 1) Both files exist. 2) `lib.rs` contains `#![deny(missing_docs)]`. 3) `cargo check -p bookstore-core` succeeds.

[ ] Create The `bookstore-server` Crate
    Create `crates/bookstore-server/Cargo.toml`, `crates/bookstore-server/src/lib.rs`, and `crates/bookstore-server/src/main.rs`. Keep `main.rs` as a thin startup wrapper and put reusable server-building logic in `lib.rs`, because the service crate will also need to support tests.
    VERIFICATION: 1) All three files exist. 2) `main.rs` is only a small wrapper around library code. 3) `cargo check -p bookstore-server` succeeds.

[ ] Retire The Old Root `src/` Entry Point
    Delete or otherwise fully retire the old root `src/main.rs` so there is only one real binary entry point in the repository. Do not leave a second unused application skeleton that could confuse a junior developer.
    VERIFICATION: 1) The root `src/main.rs` is gone or no longer compiled. 2) The workspace still resolves cleanly. 3) There is only one active binary crate.

[ ] Confirm The Workspace Is Real
    Run `cargo metadata` and `cargo check --workspace` from the repository root before moving on. Fix any manifest or path mistakes now, before adding dependencies or application code.
    VERIFICATION: 1) `cargo metadata` succeeds. 2) `cargo check --workspace` succeeds. 3) The workspace shows both crates and no unexpected packages.

## Phase 2: Add Dependencies And Module Scaffolding

[ ] Add Workspace-Shared Dependency Versions
    In the root workspace manifest, add shared versions for the crates that both workspace members will use or may use later: `serde`, `serde_json`, `thiserror`, `tracing`, `time`, and any other obviously shared utilities. Keep versions centralized so future upgrades happen in one place.
    VERIFICATION: 1) `[workspace.dependencies]` contains the shared crates. 2) The crate versions are defined only once at the workspace level where practical. 3) Child manifests can reference them with `workspace = true`.

[ ] Add The `bookstore-core` Dependency Set
    Add only the dependencies needed by the shared library crate, such as `serde`, `sqlx`, `thiserror`, `time`, `tracing`, `argon2`, `rand`, `jsonwebtoken`, `utoipa`, `parking_lot`, and `dotenvy` if the config loader lives here. Do not add Axum-only web dependencies unless `bookstore-core` truly uses them.
    VERIFICATION: 1) `crates/bookstore-core/Cargo.toml` lists only the crates it needs. 2) Web-only crates are not added without a reason. 3) `cargo check -p bookstore-core` still succeeds.

[ ] Add The `bookstore-server` Dependency Set
    Add the dependencies needed by the Axum service crate, such as `axum`, `tokio`, `tower`, `tower-http`, `tracing-subscriber`, `utoipa-swagger-ui`, `askama`, and a dependency on `bookstore-core`. Keep the server crate focused on HTTP, template rendering, and startup wiring.
    VERIFICATION: 1) `crates/bookstore-server/Cargo.toml` lists the expected web/runtime crates. 2) `bookstore-server` depends on `bookstore-core`. 3) `cargo check -p bookstore-server` succeeds.

[ ] Create The `bookstore-core` Module Tree
    Create empty modules for `config`, `domain`, `ports`, `application`, `infra`, `auth`, `api`, `admin`, `audit`, and `validation` under `crates/bookstore-core/src/`. These module names give you the hexagonal split you need without adding more crates.
    VERIFICATION: 1) Each module file or directory exists. 2) `lib.rs` declares every new module. 3) The crate still compiles after the module tree is added.

[ ] Create The `bookstore-server` Module Tree
    Create empty modules for `app`, `router`, `startup`, `state`, and `web` under `crates/bookstore-server/src/`. These modules should hold router construction, application state, template-facing handlers, and startup code so `main.rs` stays small.
    VERIFICATION: 1) Each module file or directory exists. 2) `lib.rs` declares every new server module. 3) `main.rs` stays short and readable.

[ ] Add RustDoc Headers And Empty Public Stubs
    Add module-level RustDoc comments to every new module and add the smallest possible documented public types needed to keep `#![deny(missing_docs)]` happy. This is the right moment to enforce the docs skill before the module tree grows.
    VERIFICATION: 1) Every public module has a RustDoc header. 2) Public stub types or functions have RustDoc. 3) The crate compiles without missing-doc errors.

[ ] Run The First Clean Workspace Compile
    Run `cargo check --workspace` again after the manifests and module trees exist. Stop and fix warnings or missing-module errors now instead of carrying them into later phases.
    VERIFICATION: 1) `cargo check --workspace` succeeds. 2) No warning-suppression attributes were added. 3) The project is ready for real code in the next phase.

## Phase 3: Add Configuration, Logging, And Startup Plumbing

[ ] Add The Shared `Config` Struct
    In `bookstore-core`, create one documented `Config` struct that is the single source of truth for runtime settings. Include at least database URL/path, bind address, bootstrap admin username, bootstrap admin password, JWT signing secret, cookie security mode, `RUST_LOG`, optional OTEL settings, and failed-login lockout settings.
    VERIFICATION: 1) One `Config` type exists. 2) It includes every setting named above. 3) No runtime setting is still being read ad hoc from environment variables in random modules.

[ ] Add `Config::from_env`
    Implement a documented constructor that loads configuration from environment variables and supports `.env` files through `dotenvy`. Return a module-local `thiserror` error type when required variables are missing or malformed.
    VERIFICATION: 1) `Config::from_env` exists. 2) It loads `.env` values through `dotenvy`. 3) Missing required settings produce a typed error instead of a panic.

[ ] Document The Current Environment Variables
    Update `README.md` and create `.env.example` so every field in `Config` is documented with a short meaning and placeholder value. Include `RUST_LOG`, bootstrap admin settings, cookie security settings, and any OTEL-related variables you chose to support.
    VERIFICATION: 1) `.env.example` exists. 2) Every `Config` field is documented in `README.md` and `.env.example`. 3) No required variable exists only in source code.

[ ] Add Tracing Subscriber Setup
    In the server crate, add one startup function that initializes `tracing_subscriber` with an `EnvFilter`, a compact formatter, and file/line output. Use `info!` or `debug!` for normal startup messages, and reserve `warn!` or `error!` for real problems.
    VERIFICATION: 1) The server initializes `tracing_subscriber` before serving requests. 2) The logger honors `RUST_LOG`. 3) Local startup logs include file and line information.

[ ] Add Optional OpenTelemetry Setup
    Extend the tracing setup so it can emit OTEL spans when OTEL configuration is present, while still running cleanly when OTEL is not configured. Keep this optional so local development does not require an OTEL collector.
    VERIFICATION: 1) The code path for OTEL setup exists. 2) The service can still start without OTEL settings. 3) The README documents how to enable or disable the OTEL path.

[ ] Add The SQLite Pool Builder
    Create one shared function that builds the SQLx SQLite pool and explicitly enables foreign-key enforcement on every connection. Keep this function reusable by server startup, unit tests, and future integration tests.
    VERIFICATION: 1) One pool-builder function exists. 2) The function explicitly enables SQLite foreign keys. 3) A small smoke test or local run can open the database successfully.

[ ] Add Startup Wiring And Automatic Migrations
    In the server library, add startup code that loads `Config`, builds the pool, runs SQLx migrations, constructs application state, and only then builds the router. Keep this code in `lib.rs` or `startup.rs`, not in `main.rs`.
    VERIFICATION: 1) Startup runs migrations before the server listens. 2) Startup can create a brand-new schema on an empty database. 3) `main.rs` remains a thin wrapper.

[ ] Add A Placeholder Router And Smoke Routes
    Build the first Axum router with deliberate placeholder handlers for `/healthz`, `/v1/openapi.json`, the chosen docs UI route, and `/admin/login`. The goal in this step is only to prove that the router shape and public/private route split compile.
    VERIFICATION: 1) The router includes the expected top-level routes. 2) Requests to the placeholder routes return deliberate responses instead of `404`. 3) The application can bind an HTTP port.

[ ] Run A Local Startup Smoke Test
    Start the binary locally against a temporary SQLite file and confirm that startup loads config, initializes tracing, applies migrations, and serves the placeholder routes. Fix startup failures now before adding schema or business logic.
    VERIFICATION: 1) `cargo run -p bookstore-server` reaches a listening state with valid env vars. 2) `/healthz` and the placeholder docs path respond. 3) Startup logs clearly show the major boot steps.

## Phase 4: Create The Database Migrations

[ ] Create The Migration Naming Scheme
    Create the `migrations/` directory contents using a simple sequential naming scheme such as `0001_*.sql`, `0002_*.sql`, and so on. Reserve one file per schema change so a junior developer can see what each migration is responsible for.
    VERIFICATION: 1) The `migrations/` directory exists. 2) The numbering scheme is obvious from the filenames. 3) Later migrations follow the same scheme.

[ ] Create The `books` Migration
    Add the migration that creates `books` with a database-generated integer primary key and the scalar columns `title`, `subtitle`, `description`, and `isbn`. Add a database-level check that trimmed `title` is not empty so the invariant is enforced even if application validation is bypassed.
    VERIFICATION: 1) Applying migrations creates the `books` table. 2) The table has all four scalar columns plus the primary key. 3) The migration contains a non-empty-title check.

[ ] Create The `authors` Migration
    Add the migration that creates `authors` with `id`, `name`, and `normalized_name`. Make `normalized_name` unique, because the spec requires case-insensitive and whitespace-normalized matching without duplicate stored authors.
    VERIFICATION: 1) Applying migrations creates the `authors` table. 2) `normalized_name` exists. 3) The uniqueness constraint exists on `normalized_name`.

[ ] Create The `book_authors` Migration
    Add the migration that creates `book_authors` with `book_id`, `author_id`, both foreign keys, cascade-delete behavior, and a unique constraint on the pair. Do not rely on application code alone for this relationship integrity.
    VERIFICATION: 1) Applying migrations creates `book_authors`. 2) The `(book_id, author_id)` pair is unique. 3) Deleting a parent row cascades into the join table.

[ ] Create The `tags` Migration
    Add the migration that creates `tags` with an integer primary key and a unique normalized `tag` column. Add a database-level check that rejects empty values or values containing spaces, so the table only accepts single-word normalized tags.
    VERIFICATION: 1) Applying migrations creates `tags`. 2) The `tag` column is unique. 3) The migration contains a check that rejects invalid tag shapes.

[ ] Create The `book_tags` Migration
    Add the migration that creates `book_tags` with `book_id`, `tag_id`, both foreign keys, cascade-delete behavior, and a unique constraint on the pair. This table should mirror the same integrity rules as `book_authors`.
    VERIFICATION: 1) Applying migrations creates `book_tags`. 2) The `(book_id, tag_id)` pair is unique. 3) Deleting a parent row cascades into the join table.

[ ] Create The `admins` Migration
    Add the migration that creates `admins` with `id`, `username`, `normalized_username`, `password_hash`, `must_change_password`, and `session_version`. Make `normalized_username` unique so uniqueness and login matching are case-insensitive.
    VERIFICATION: 1) Applying migrations creates `admins`. 2) `normalized_username` is unique. 3) The table contains both `must_change_password` and `session_version`.

[ ] Create The `api_keys` Migration
    Add the migration that creates `api_keys` with an internal primary key, label, key prefix, key hash or verifier, `created_at`, `last_used_at`, `revoked_at`, and `created_by_admin_id`. Do not add a column for the raw API key secret.
    VERIFICATION: 1) Applying migrations creates `api_keys`. 2) No column stores the raw API key. 3) All required metadata columns are present.

[ ] Create The `audit_log` Migration
    Add the migration that creates `audit_log` with `acting_admin_id`, `action_type`, `target_entity_type`, nullable `target_entity_id`, `created_at`, and `metadata`. Store `metadata` in a SQLite `TEXT` column because this plan froze audit metadata as JSON text.
    VERIFICATION: 1) Applying migrations creates `audit_log`. 2) Every required column exists. 3) The `metadata` column is present as the chosen structured storage field.

[ ] Create The Secondary Indexes Migration
    Add a separate migration that creates the indexes needed by the planned lookup paths: `authors.normalized_name`, `admins.normalized_username`, both columns on each join table, `tags.tag`, `api_keys.key_prefix`, and timestamp fields used for newest-first or operational listings.
    VERIFICATION: 1) The migration contains explicit `CREATE INDEX` statements. 2) Each important lookup path has an obvious supporting index. 3) The index migration is separate and easy to review.

[ ] Run Migrations Twice Against A Fresh Database
    Use a new empty SQLite database file and run the migration set from scratch, then run the same migration command a second time. This confirms the schema boots cleanly and repeated startup does not break an already-migrated database.
    VERIFICATION: 1) The first migration run succeeds on an empty database. 2) The second run succeeds without destroying data. 3) The resulting database contains all planned tables and indexes.

## Phase 5: Add Domain Types, Validation, And Shared API Shapes

[ ] Add ID Newtypes
    In `bookstore-core/src/domain/ids.rs`, define documented newtypes for `BookId`, `AuthorId`, `TagId`, `AdminId`, `ApiKeyId`, and `AuditLogId`. Change later domain and service signatures to use these newtypes instead of bare integers.
    VERIFICATION: 1) Each id type exists as its own type. 2) No id type is implicitly interchangeable with another. 3) The code compiles with the new module in place.

[ ] Add Normalized-Value Newtypes
    Create documented wrapper types for `NormalizedAuthorName`, `NormalizedUsername`, and `NormalizedTag`. Keep display text separate from normalized lookup keys so the code never has to guess which string it is holding.
    VERIFICATION: 1) Each normalized value has its own type. 2) The code distinguishes normalized and display strings. 3) The new types are available to validation and repository code.

[ ] Add Pure Domain Types And Audit Enums
    Create documented domain structs for books, authors, tags, admins, API keys, and audit entries, plus enums for audit action type and target entity type. Keep these types free of SQLx row annotations wherever possible so the domain layer stays storage-agnostic.
    VERIFICATION: 1) The core business types exist. 2) Audit action/entity values are enums, not free-form text. 3) The domain module does not depend on SQL row structs for its public API.

[ ] Add Shared Validation Constants
    Create one constants module that contains the exact numeric limits frozen in Phase 0. Every validator, request type, and test must read limits from this one place instead of duplicating numbers.
    VERIFICATION: 1) One shared limits module exists. 2) The chosen limits from Phase 0 appear there. 3) No duplicate hard-coded limits are needed in later modules.

[ ] Add The Whitespace Normalization Helper
    Implement one pure helper that trims leading and trailing whitespace and collapses repeated internal whitespace to single spaces. Use this as the base building block for author-name and username normalization.
    VERIFICATION: 1) The helper exists in shared code. 2) Unit tests cover leading spaces, trailing spaces, repeated spaces, and already-clean input. 3) The helper is documented as pure.

[ ] Add Author And Username Normalization Helpers
    Build one helper for author names and one helper for admin usernames on top of the whitespace helper. Each helper must return the normalized lookup value while allowing the caller to keep or store the display form separately.
    VERIFICATION: 1) Both helpers exist. 2) Unit tests prove that case and whitespace variants normalize to the same lookup value. 3) The helpers do not destroy the original display-form input.

[ ] Add Tag Parsing And Validation
    Implement a shared tag parser that trims input, lowercases it, rejects empty strings, and rejects values containing spaces. Return a field-level validation error instead of silently accepting invalid multi-word tags.
    VERIFICATION: 1) A shared tag parser exists. 2) Unit tests cover valid tags, uppercase input, empty input, and tags containing spaces. 3) Invalid tags return a typed validation error.

[ ] Add Text, Password, And Search Validators
    Implement reusable validators for required strings, optional strings, password policy, and bounded search text. Use the shared limits module so later handlers and forms get consistent behavior and consistent field names in errors.
    VERIFICATION: 1) Shared validators exist for required text, optional text, passwords, and search queries. 2) Unit tests cover both valid and invalid cases. 3) The code does not repeat raw limit numbers.

[ ] Add Pagination Types
    Create shared request and response types for pagination, including `page`, `per_page`, `total`, and `items`. Default `per_page` to `25`, reject `page < 1`, reject `per_page > 100`, and make the error path explicit instead of silently clamping values.
    VERIFICATION: 1) Shared pagination types exist. 2) Tests cover defaults and invalid values. 3) The response envelope shape matches the spec.

[ ] Add API DTOs And Error Shapes
    Create DTOs for book summaries, book details, author summaries, author details, tag summaries, admin summaries, API key summaries, audit-log items, and paginated response envelopes. Derive `utoipa::ToSchema` for public API request and response types, and add one structured API error envelope plus field-error items.
    VERIFICATION: 1) DTOs exist for every public response shape named above. 2) Book DTOs use author-object arrays and normalized tag-string arrays. 3) The shared API error shape can represent both general and field-level errors.

[ ] Add Unit Tests For The Common Helpers
    Write focused unit tests for the shared limits, normalization helpers, tag parser, password validator, search validator, pagination types, and API error serialization. Keep these tests in the same modules as the helper code they exercise.
    VERIFICATION: 1) Each shared helper module has direct tests. 2) `cargo test -p bookstore-core` succeeds. 3) The tests cover both success and failure paths.

## Phase 6: Add Security And Authentication Primitives

[ ] Add Password Hashing Helpers
    Implement documented helper functions for hashing and verifying admin passwords with Argon2id. Keep the hashing parameters in one place so future policy changes do not require editing multiple modules.
    VERIFICATION: 1) Hash and verify helpers exist. 2) Tests prove a correct password succeeds and an incorrect password fails. 3) The helper uses Argon2id, not a placeholder hash.

[ ] Add API Key Secret Generation
    Implement a helper that generates a long opaque API key secret plus a short display prefix. Do not use UUID-shaped tokens, and do not expose predictable structure beyond the short prefix used for admin display.
    VERIFICATION: 1) The helper returns a long opaque secret and a short prefix. 2) The prefix can be shown without revealing the full secret. 3) The generated secret path does not use UUID formatting.

[ ] Add API Key Hash And Verify Helpers
    Implement helpers that store only a verifier or hash for API keys and can later verify a presented bearer secret after lookup by prefix. The raw secret must only exist at creation time and in memory during verification.
    VERIFICATION: 1) Raw API keys are never written to the database by these helpers. 2) A freshly generated secret verifies successfully. 3) A wrong secret fails verification.

[ ] Add The Admin JWT Claims Type
    Define the JWT claims used for admin authentication, including admin id, expiration, and `session_version`. This type should be the only source of truth for what goes into the admin auth cookie token.
    VERIFICATION: 1) One claims type exists. 2) It includes the admin id, expiration, and `session_version`. 3) It is documented so another developer can tell why each claim exists.

[ ] Add JWT Encode And Decode Helpers
    Implement helper functions that issue and verify admin JWTs with a fixed 8-hour expiration and no sliding refresh behavior. Return typed errors for expired, malformed, or invalid-signature tokens.
    VERIFICATION: 1) Issued tokens expire after exactly 8 hours. 2) Expired tokens are rejected. 3) There is no code path that silently extends token lifetime on ordinary requests.

[ ] Add The Admin Auth Cookie Builder
    Create one helper that builds the admin auth cookie with `HttpOnly`, `SameSite=Lax`, a fixed 8-hour lifetime, and environment-controlled `Secure` behavior. Reuse this helper for login, forced password change, and logout cookie updates.
    VERIFICATION: 1) One helper is responsible for the auth-cookie attributes. 2) The helper can switch `Secure` on or off based on configuration. 3) Tests or assertions confirm the lifetime and `SameSite=Lax` setting.

[ ] Add Double-Submit CSRF Helpers
    Implement the stateless CSRF-token generation and verification helpers used by the admin site. Choose one exact transport pattern now, such as a CSRF cookie plus a hidden form field, and keep the design stateless.
    VERIFICATION: 1) CSRF generation and verification helpers exist. 2) Matching values pass and missing or mismatched values fail. 3) No server-side session store is introduced for CSRF.

[ ] Add The Failed-Login Tracker
    Implement the in-memory failed-login tracker chosen in Phase 0, including functions to record a failure, clear failures after successful login, and decide whether a normalized username is currently locked out. Keep the shared mutable state behind `parking_lot::Mutex`, not `RwLock`.
    VERIFICATION: 1) The tracker implements the 5-failures-in-15-minutes rule. 2) Successful login can clear or reset failures according to the chosen policy. 3) The shared state uses `parking_lot::Mutex`.

[ ] Add Security-Focused Unit Tests
    Write tests for password hashing, API key generation and verification, JWT encode/decode, cookie settings, CSRF helpers, and failed-login tracking. These tests should prove real behavior rather than asserting trivial facts.
    VERIFICATION: 1) Each security helper has at least one direct test. 2) `cargo test -p bookstore-core` succeeds. 3) Failure-path tests are included for expired tokens, wrong passwords, wrong keys, bad CSRF values, and lockout behavior.

## Phase 7: Build Ports, Repositories, And Bootstrap Services

[ ] Define The Repository And Service Ports
    In the `ports` module, define traits for the read and write operations the application layer needs: books, authors, tags, admins, API keys, audit logging, and health checks. Keep these traits expressed in domain types and newtypes, not raw SQL row structs.
    VERIFICATION: 1) The main repository traits exist. 2) The traits use domain types or newtypes. 3) The application layer can depend on traits instead of SQLx directly.

[ ] Create The `SqliteStore` Adapter
    In the infrastructure layer, create a `SqliteStore` type that owns or borrows the SQLx pool and will implement the repository ports. Keep its construction simple so it can be injected into services at startup.
    VERIFICATION: 1) `SqliteStore` exists. 2) It is clearly located in the infrastructure layer. 3) The server can construct it from the shared pool.

[ ] Add Repository Error Types
    Give each repository area its own `thiserror` error type instead of creating one global error enum for the whole crate. When mapping lower-level errors, log the internal detail with `tracing` before converting to sanitized higher-level errors.
    VERIFICATION: 1) Repository modules have module-local error types. 2) Error mapping includes `tracing` calls. 3) No single catch-all error enum is used for unrelated modules.

[ ] Add Row Structs For Books, Authors, Tags, And Join Tables
    Create SQLx row structs for `books`, `authors`, `tags`, `book_authors`, and `book_tags`. Keep them in the infrastructure layer and do not let handlers or templates work with raw row structs directly.
    VERIFICATION: 1) Each table has a row struct. 2) The row structs live in infrastructure code. 3) Handlers do not need to parse ad hoc SQL row tuples.

[ ] Add Row Structs For Admins, API Keys, And Audit Log
    Create SQLx row structs for `admins`, `api_keys`, and `audit_log`, including the fields needed for auth, admin listings, and audit inspection. Keep secret-bearing concepts out of field names unless they are hashes or verifiers.
    VERIFICATION: 1) The three row structs exist. 2) Their fields cover the data required by the spec. 3) No field name implies raw secret storage.

[ ] Add Mapping Helpers Between Rows, Domain Types, And DTOs
    Implement small mapping functions that convert SQLx row structs into domain types and API/admin DTOs. Keep these helpers in repository or adapter code so handler code stays thin and does not contain manual mapping logic everywhere.
    VERIFICATION: 1) Mapping helpers exist for the major row types. 2) Row-to-domain and domain-to-DTO boundaries are explicit. 3) Handlers do not have to hand-map raw query output.

[ ] Add The Bootstrap Admin Startup Service
    Implement a startup service that checks whether any admin row exists and, if not, inserts the bootstrap admin from configuration with `must_change_password = true`. Fail startup hard if no admin exists and the bootstrap password environment variable is missing.
    VERIFICATION: 1) Empty databases get the bootstrap admin when valid env vars are present. 2) Empty databases fail startup when the required bootstrap password is missing. 3) Existing admin rows are left unchanged on later startups.

[ ] Add The Health Query Helper And Finish Startup Wiring
    Add one repository helper that checks database connectivity with a simple query such as `SELECT 1`, and finish wiring `SqliteStore`, the bootstrap-admin service, and the failed-login tracker into server startup state. This prepares the application for real handlers in the next phases.
    VERIFICATION: 1) The health helper exists and can run a simple DB check. 2) Application state contains the store and the required auth helpers. 3) The server still boots successfully after the wiring change.

## Phase 8: Implement Read-Side Services First

[ ] Implement The Books List Query
    Add the repository function for the paginated books list, including exact `COUNT(*)`, stable title ordering, optional search, and bounded related-data loading for authors and tags. Fetch the page of books first, then load all related authors and tags for that page in separate bounded queries instead of issuing N+1 follow-up queries.
    VERIFICATION: 1) The function returns `items`, `page`, `per_page`, and `total`. 2) The code uses bounded query counts rather than one query per book. 3) Tests cover empty results and at least one multi-author, multi-tag book.

[ ] Implement The Book Detail Query
    Add the repository function for loading one book with all of its authors and tags. Keep the query path bounded, return a not-found result when the book does not exist, and sort authors and tags in the response order required by the spec.
    VERIFICATION: 1) Existing books return the full combined shape. 2) Missing books produce a not-found result. 3) Tests cover a book with multiple authors and tags.

[ ] Implement The Authors List Query
    Add the repository function for paginated author listings with exact totals, stable name ordering, and case-insensitive contains search over author names. Keep the response shape simple because related books are fetched by a separate endpoint.
    VERIFICATION: 1) The function returns paginated authors and an exact total. 2) Search is case-insensitive contains match. 3) Tests cover sorting and filtering behavior.

[ ] Implement The Author Detail Query
    Add the repository function for loading one author without embedding related books. This query should stay intentionally small so the API contract remains clean and predictable.
    VERIFICATION: 1) Existing authors return author-only data. 2) Missing authors produce a not-found result. 3) Tests prove the response does not accidentally include book lists.

[ ] Implement The Author-Books Query
    Add the repository function for `GET /v1/authors/{author_id}/books`. First confirm the parent author exists, then return a paginated book-summary list using the same book-summary mapping rules as the main books list.
    VERIFICATION: 1) Missing parent authors return not found. 2) Existing authors with zero books return an empty paginated list. 3) Tests cover both cases.

[ ] Implement The Tags List Query
    Add the repository function that lists normalized tags plus `book_count`, sorted by tag ascending and paginated from the start. If you allow search on this route, keep the search semantics simple and aligned with the rest of the application.
    VERIFICATION: 1) Each returned item includes `tag` and `book_count`. 2) Results are sorted by normalized tag ascending. 3) Tests cover counts and ordering.

[ ] Implement The Tag-Books Query
    Add the repository function for `GET /v1/tags/{tag}/books`. Normalize the incoming tag path value, confirm the parent tag exists, and then return a paginated book-summary list for that tag.
    VERIFICATION: 1) Missing parent tags return not found. 2) Existing tags with zero books return an empty paginated list. 3) Tests cover normalization and not-found behavior.

[ ] Implement The Admin Users List Query
    Add the repository function used by the admin-users page. It should paginate, sort by username ascending, support search on normalized username semantics, and expose only safe display fields.
    VERIFICATION: 1) The function paginates and sorts correctly. 2) Search follows normalized username rules. 3) Password hashes are not included in the returned display type.

[ ] Implement The API Keys List Query
    Add the repository function used by the API-keys admin page. Return label, prefix, created time, last-used time, revoked time, and creator identity without ever exposing a raw secret.
    VERIFICATION: 1) The returned list includes the required metadata. 2) Revoked keys remain visible. 3) No raw secret or verifier is returned in the display DTO.

[ ] Implement The Audit-Log List Query
    Add the repository function used by the audit-log page with newest-first ordering, pagination, and simple search/filter support. Keep the results read-only and shaped for operator inspection.
    VERIFICATION: 1) Results are ordered newest first. 2) Pagination and search work together. 3) Tests cover empty results and a multi-row log.

## Phase 9: Implement Book And Relationship Write Services

[ ] Add Book Create And Update Request Models
    Create the shared request types for book create and full-replacement update. Model `authors` as a mixed array of author-id references and author-name references, and model `tags` as raw strings that will be normalized before persistence.
    VERIFICATION: 1) The request types serialize and deserialize correctly. 2) The `authors` field can represent both ids and names. 3) Unit tests cover at least one example of each author-reference form.

[ ] Add Duplicate Inline-Reference Detection
    Implement shared validation that rejects duplicate authors and duplicate tags inside a single book write before any database transaction starts. This must catch duplicate ids, duplicate names, id/name references to the same author, and tags that become duplicates after normalization.
    VERIFICATION: 1) Duplicate inline authors are rejected. 2) Duplicate normalized tags are rejected. 3) Validation errors identify the correct field.

[ ] Add The Author-Resolution Helper
    Implement shared author-resolution logic for inline book writes. Existing author ids must either load successfully or return not found, and submitted author names must normalize and then either reuse an existing author or create a new one.
    VERIFICATION: 1) Existing author ids resolve correctly. 2) Missing author ids return not found. 3) Matching normalized names reuse existing authors instead of creating duplicates.

[ ] Add The Tag-Resolution Helper
    Implement shared tag-resolution logic for inline book writes. Normalize incoming tags, reject invalid ones, and create or reuse `tags` rows as needed before join rows are written.
    VERIFICATION: 1) Valid tags normalize correctly. 2) Invalid tags fail before any partial write occurs. 3) Existing matching tags are reused instead of duplicated.

[ ] Add The Book-Create Transaction
    Implement the transactional service for `POST /v1/books`. Insert the book row, resolve authors and tags, write the join rows, and then return the newly created full book resource.
    VERIFICATION: 1) Successful create writes the book and all required relationships. 2) Failed validation or missing author ids leave no partial rows behind. 3) Tests cover new authors, reused authors, and tags in one create flow.

[ ] Add The Book-Update Transaction
    Implement the transactional service for `PUT /v1/books/{id}` as a full replacement of scalar fields and relationships. Replace old author/tag joins with exactly the submitted state and return the full updated book resource.
    VERIFICATION: 1) Omitted old relationships are removed. 2) New submitted relationships are added. 3) Missing book ids return not found.

[ ] Add The Orphan-Tag Cleanup Helper
    Implement a shared helper that deletes tags which no longer belong to any books after update or delete operations. Keep this logic in one place so every write path follows the same lifecycle rule.
    VERIFICATION: 1) Orphaned tags are removed automatically. 2) Tags still referenced by other books remain. 3) Tests cover both outcomes.

[ ] Add The Book-Delete Transaction
    Implement the service for `DELETE /v1/books/{id}`. Delete the book, rely on database cascades for join-table cleanup, run orphan-tag cleanup, and return success without a response body.
    VERIFICATION: 1) Existing books delete successfully. 2) Missing books return not found. 3) Join rows disappear and orphaned tags are cleaned up.

[ ] Add The Book-Author Association Services
    Implement the create and delete services for `POST /v1/books/{book_id}/authors/{author_id}` and `DELETE /v1/books/{book_id}/authors/{author_id}`. The delete path must refuse to leave a book with zero authors.
    VERIFICATION: 1) Safe create and delete operations succeed. 2) Removing the final author from a book is rejected. 3) Missing parents or missing associations are handled consistently.

[ ] Add The Book-Tag Association Services
    Implement the create and delete services for `POST /v1/books/{book_id}/tags/{tag}` and `DELETE /v1/books/{book_id}/tags/{tag}`. Normalize the incoming tag path value and run orphan-tag cleanup after successful delete operations.
    VERIFICATION: 1) Tag path values are normalized before lookup. 2) Missing books or missing tags are handled consistently. 3) Deleting the last use of a tag removes the orphaned tag row.

[ ] Add Database-Backed Tests For Book Invariants
    Write integration tests that exercise the book write services against a fresh SQLite database. Cover at least one-author-per-book enforcement, duplicate-inline-reference rejection, tag cleanup, and safe or unsafe relationship removal.
    VERIFICATION: 1) The major book and relationship invariants have direct tests. 2) The tests run against a fresh database. 3) `cargo test --workspace` includes these cases and passes.

## Phase 10: Implement Author, Admin, API Key, And Audit Write Services

[ ] Add The Standalone Author-Create Service
    Implement the service for `POST /v1/authors` that validates the name, normalizes it, and returns `409 Conflict` on duplicate normalized names. Do not silently reuse the existing author in this standalone flow.
    VERIFICATION: 1) Unique authors are created successfully. 2) Duplicate normalized names return conflict. 3) Tests cover both cases.

[ ] Add The Standalone Author-Update Service
    Implement the service for `PUT /v1/authors/{id}` that updates display name and normalized name. If the rename would collide with a different existing normalized name, return conflict instead of merging authors.
    VERIFICATION: 1) Existing authors can be renamed. 2) Missing ids return not found. 3) Rename collisions return conflict.

[ ] Add The Standalone Author-Delete Service
    Implement the service for `DELETE /v1/authors/{id}` that rejects deletes which would leave any book with zero authors. Use one clear typed error for the invariant violation so the API and admin UI can map it consistently.
    VERIFICATION: 1) Safe author deletes succeed. 2) Unsafe deletes are rejected. 3) Missing ids return not found.

[ ] Add The Admin-Create Service
    Implement the shared service used by the admin UI to create another admin. Validate case-insensitive username uniqueness, validate the temporary password, hash it, set `must_change_password = true`, and store the new row.
    VERIFICATION: 1) New admins can be created with temporary passwords. 2) Username collisions are rejected case-insensitively. 3) Stored rows set `must_change_password = true`.

[ ] Add The Admin Self-Service Password-Change Service
    Implement the service used by the forced password-change flow and any future self-service password change. Hash the new password, clear `must_change_password`, and increment `session_version` so old tokens become invalid immediately.
    VERIFICATION: 1) The stored password hash changes. 2) `must_change_password` is cleared after a successful change. 3) `session_version` changes so old cookies become invalid.

[ ] Add The Admin-Set Password Reset Service
    Implement the service used when one admin resets another admin's password. Reuse the same password policy, store the new hash, mark the target admin as `must_change_password = true`, and increment the target admin's `session_version`.
    VERIFICATION: 1) Reset passwords follow the same policy as self-service changes. 2) The target admin is forced to change the password on next login. 3) Existing sessions for the target admin become invalid.

[ ] Add The Admin-Delete Service
    Implement the shared admin-delete service that rejects self-deletion and deletion of the last remaining admin account. Keep the rule in shared service code so the admin UI cannot bypass it accidentally.
    VERIFICATION: 1) Self-delete is rejected. 2) Deleting the last remaining admin is rejected. 3) Deleting another admin in a multi-admin system succeeds.

[ ] Add The API-Key-Create Service
    Implement the shared service that generates a new secret, derives the display prefix, stores only the verifier/hash plus metadata, and returns the raw secret exactly once to the caller. Also store the creating admin id on the row.
    VERIFICATION: 1) The database stores metadata and verifier but not the raw secret. 2) The caller receives the raw secret at creation time. 3) The created key can later be verified by the auth helper.

[ ] Add The API-Key-Revoke Service
    Implement the shared service that revokes an API key by setting `revoked_at` while leaving the row visible for operational inspection. Keep revoked keys listable in the admin UI.
    VERIFICATION: 1) Revoking a key sets `revoked_at`. 2) Revoked keys remain visible in list queries. 3) Revoked keys are rejected by auth verification.

[ ] Add The API-Key-Rotate Service
    Implement key rotation as "revoke old key, create new key" rather than editing the old row in place. Return the new raw secret exactly once.
    VERIFICATION: 1) Rotation creates a new row. 2) The old row is marked revoked. 3) The new raw secret is shown exactly once.

[ ] Add Successful API-Key Usage Tracking And The Audit Writer
    Implement the repository update that sets `last_used_at` after successful API-key-authenticated requests, and implement the append-only audit writer that records action type, target entity, target id, acting admin id, and safe metadata. Keep both pieces reusable so handlers and admin flows can call them without rewriting logic.
    VERIFICATION: 1) Successful API key use updates `last_used_at`. 2) Invalid or revoked key attempts do not update `last_used_at`. 3) The audit writer stores only safe metadata.

[ ] Add Database-Backed Tests For Author, Admin, API Key, And Audit Invariants
    Write integration tests that cover author uniqueness, safe author deletion, admin uniqueness, last-admin protection, password-reset session invalidation, API-key revocation, API-key rotation, `last_used_at` updates, and safe audit-log writes. These tests should exercise actual repository and service behavior, not mocks.
    VERIFICATION: 1) Each major invariant named above has at least one direct test. 2) The tests run against a fresh SQLite database. 3) `cargo test --workspace` passes with these cases included.

## Phase 11: Wire The JSON API

[ ] Add API-Key Bearer Authentication Middleware
    Implement the Axum extractor or middleware that parses `Authorization: Bearer <token>`, looks up the API key by prefix, verifies the full secret, rejects revoked keys, and attaches auth context for handlers. Keep this auth path completely separate from admin cookie auth.
    VERIFICATION: 1) Missing headers are rejected. 2) Malformed bearer headers are rejected. 3) Valid keys authenticate and revoked keys fail.

[ ] Add Shared HTTP Error Mapping
    Create one HTTP-layer mapping from typed service errors into consistent JSON responses. Map validation failures to structured field errors, missing resources to `404`, conflicts to `409`, and successful deletes to `204` with no body.
    VERIFICATION: 1) One shared error-mapping path exists. 2) Validation, not-found, and conflict cases produce the expected status codes. 3) Handlers do not invent ad hoc JSON error shapes.

[ ] Add The Real `/healthz` Handler
    Replace the placeholder `/healthz` route with a real handler that checks both process liveness and database connectivity through the shared health query helper. Do not reduce this endpoint to a hard-coded in-memory success response.
    VERIFICATION: 1) Healthy process plus healthy database returns success. 2) Broken database connectivity makes `/healthz` fail. 3) The route remains public.

[ ] Add The OpenAPI Document Builder
    Define the `utoipa` OpenAPI document for the versioned JSON API and register every `/v1` path plus every public request and response schema. Keep admin pages and cookie-auth routes out of this API document.
    VERIFICATION: 1) The OpenAPI JSON route returns a valid document. 2) The document contains the `/v1` endpoints and schemas. 3) The document does not accidentally include `/admin` pages.

[ ] Add The Versioned Docs UI Route
    Serve the public docs UI at the exact path frozen in Phase 0 and point it at `/v1/openapi.json`. This route must be public and should work without an API key or admin login.
    VERIFICATION: 1) The docs UI loads in a browser. 2) It fetches `/v1/openapi.json`. 3) No authentication is required to open it.

[ ] Wire The Book Read Handlers
    Add handlers for `GET /v1/books` and `GET /v1/books/{id}` that parse query/path input, call the shared read services, and return the documented paginated or detail JSON shapes. Do not put SQL directly in handlers.
    VERIFICATION: 1) Valid read requests return `200` with the expected JSON shapes. 2) Invalid pagination returns structured validation errors. 3) Missing books return `404`.

[ ] Wire The Book Write Handlers
    Add handlers for `POST /v1/books`, `PUT /v1/books/{id}`, and `DELETE /v1/books/{id}` that call the shared transactional services. Return `201` for create, `200` for update, and `204` for delete with the created or updated full resource in the success body where required.
    VERIFICATION: 1) Create returns `201` and the created resource. 2) Update returns `200` and the updated resource. 3) Delete returns `204` with no body.

[ ] Wire The Author Handlers
    Add handlers for `GET /v1/authors`, `GET /v1/authors/{id}`, `GET /v1/authors/{author_id}/books`, `POST /v1/authors`, `PUT /v1/authors/{id}`, and `DELETE /v1/authors/{id}`. Reuse the shared read and write services so the standalone-author rules stay consistent between API and admin UI.
    VERIFICATION: 1) Author reads and writes return the documented status codes. 2) Rename collisions return `409`. 3) Parent-not-found cases for `author_id/books` return `404`.

[ ] Wire The Tag And Association Handlers
    Add handlers for `GET /v1/tags`, `GET /v1/tags/{tag}/books`, `POST /v1/books/{book_id}/authors/{author_id}`, `DELETE /v1/books/{book_id}/authors/{author_id}`, `POST /v1/books/{book_id}/tags/{tag}`, and `DELETE /v1/books/{book_id}/tags/{tag}`. Normalize incoming tag path values before using them.
    VERIFICATION: 1) Tag list items include `tag` and `book_count`. 2) Association routes work with the shared services. 3) Invalid or missing parents map to the correct typed errors and status codes.

[ ] Register Public And Protected API Routes
    Assemble the final router so `/healthz`, `/v1/openapi.json`, and the docs UI path stay public, while the rest of `/v1` is protected by API-key middleware. Keep `/admin` on its own cookie-auth path and do not let admin login imply API access.
    VERIFICATION: 1) Public routes are reachable without auth. 2) Protected `/v1` routes reject missing or bad API keys. 3) `/admin` and `/v1` use separate auth mechanisms.

[ ] Add HTTP-Layer Tests For Representative API Behavior
    Write focused handler or router tests that prove the JSON API returns the correct statuses and structured error bodies for success, validation failure, not found, conflict, and unauthorized cases. Cover at least one representative endpoint for each category rather than asserting only obvious framework behavior.
    VERIFICATION: 1) The tests assert both status codes and body shapes. 2) `201`, `200`, `204`, `404`, `409`, and auth failure cases are represented. 3) `cargo test --workspace` passes with these tests included.

## Phase 12: Build The Admin Authentication Shell

[ ] Add Askama Template Setup And Static Asset Serving
    Wire `askama` into the server crate and add a simple route for static assets under `static/`. Keep templates in `templates/admin/` so later admin pages all render from one predictable location.
    VERIFICATION: 1) The server can render an Askama template. 2) Static assets can be served from the chosen path. 3) Template and asset paths match the frozen design from Phase 0.

[ ] Add The Shared Admin Layout
    Create the base admin layout template using Bootstrap 5 with a dark blue theme, clear navigation, breadcrumbs, a flash-message area, and the required footer text from the UI skill. Use this layout so later pages do not duplicate the full HTML shell.
    VERIFICATION: 1) The layout template exists. 2) A simple page can render inside it. 3) The footer text and navigation shell are visible.

[ ] Add The Shared Admin CSS
    Create `static/css/admin.css` for the small amount of styling needed on top of Bootstrap. Use it for layout polish, mobile-friendly spacing, and the chosen dark-blue theme instead of scattering inline styles through templates.
    VERIFICATION: 1) The CSS file exists. 2) The base layout loads it. 3) The admin shell renders with the intended theme on desktop and mobile widths.

[ ] Add The Admin Login Page
    Create the server-rendered `GET /admin/login` page with labeled username and password fields, a hidden CSRF field, and space for inline error messages. Keep this page outside the authenticated admin shell if that makes the flow simpler.
    VERIFICATION: 1) Visiting `/admin/login` renders the form. 2) The form includes username, password, and CSRF inputs. 3) The page is reachable without being logged in.

[ ] Add The Admin Login Handler
    Implement `POST /admin/login` so it normalizes the username, checks the failed-login tracker, verifies the password, sets the auth cookie on success, and re-renders the form with a useful error on failure. Successful login for admins with `must_change_password = true` should redirect to the forced password-change page.
    VERIFICATION: 1) Valid credentials log the admin in. 2) Invalid credentials show an error without crashing. 3) Lockout behavior applies after 5 failures in 15 minutes.

[ ] Add Cookie-Based Admin Auth Middleware
    Implement the middleware or extractor that reads the admin JWT cookie, verifies the token, loads the admin row, and checks `session_version`. This middleware should be the single gate for authenticated `/admin` routes.
    VERIFICATION: 1) Valid cookies authenticate the request. 2) Missing or bad cookies redirect to login or reject access. 3) Old cookies fail after `session_version` changes.

[ ] Add The Must-Change-Password Guard
    Add a second guard for authenticated admin routes that blocks access to the rest of `/admin` when `must_change_password = true`. Allow only the forced password-change page, its POST handler, and logout while the flag remains set.
    VERIFICATION: 1) Flagged admins are redirected away from the normal admin UI. 2) Unflagged admins can access the normal admin UI. 3) Logout still works while the flag is set.

[ ] Add The Forced Password-Change Page
    Create the server-rendered page that shows the mandatory password-change form with labeled fields, CSRF input, and Bootstrap inline validation areas. This page must only be accessible to authenticated admins who are currently forced to change password.
    VERIFICATION: 1) The page renders only for authenticated, flagged admins. 2) The form includes CSRF protection. 3) The template has places for inline validation errors.

[ ] Add The Forced Password-Change Handler
    Implement the POST handler that validates the new password, updates the stored hash, clears `must_change_password`, increments `session_version`, issues a fresh cookie, and redirects into the admin UI using PRG. Re-render the page with inline errors when validation fails.
    VERIFICATION: 1) Successful changes keep the admin logged in with a new cookie. 2) Old cookies stop working. 3) Invalid input re-renders the form with field errors.

[ ] Add Logout And Flash-Message Support
    Implement `POST /admin/logout` with CSRF protection and add one-time flash-message support for PRG flows. Use flash messages for successful login-related redirects, password changes, and later CRUD operations.
    VERIFICATION: 1) Logout clears the auth cookie immediately. 2) Missing or bad CSRF values are rejected. 3) A flash message can be shown once and then disappears on refresh.

[ ] Add Accessibility Checks To The Auth Screens
    Review the login and forced-password-change templates for labels, form error association, focus order, button text, and mobile layout. Add any needed ARIA or descriptive text now before the rest of the admin UI copies these patterns.
    VERIFICATION: 1) Every field has a visible label. 2) Validation feedback is associated with the correct input. 3) The pages remain usable on narrow screens.

## Phase 13: Build The Admin Book And Author Screens

[ ] Add The Admin Home Page
    Create the authenticated `/admin` landing page with links to books, authors, admins, API keys, audit log, and logout. Keep it simple and obvious so an operator can reach every major screen in one click.
    VERIFICATION: 1) Logged-in admins can open `/admin`. 2) The page links to every planned admin section. 3) Unauthenticated users are redirected away.

[ ] Add The Books List Page
    Create `/admin/books` with pagination, search, and enough columns to identify each book quickly. Reuse the shared books-list service path so admin search semantics match the JSON API.
    VERIFICATION: 1) The page renders paginated books. 2) Search behavior matches the API semantics. 3) The page does not cause per-row N+1 author or tag queries.

[ ] Add The Reusable Book Form Partial
    Create one shared template partial for the book form fields so create and edit screens do not duplicate markup. Include fields for title, subtitle, description, ISBN, authors, tags, CSRF, and inline validation messages.
    VERIFICATION: 1) One reusable book-form partial exists. 2) Both create and edit pages can use it. 3) The partial includes places for field errors.

[ ] Add The Book Create Screen
    Create the GET page and POST handler for adding a new book from `/admin/books/new`. The POST handler must call the shared book-create service, preserve non-password user input on validation failure, and use PRG plus a flash message on success.
    VERIFICATION: 1) The create page renders correctly. 2) Valid submissions create a book and redirect. 3) Invalid submissions re-render with inline errors and preserved non-password values.

[ ] Add The Book Edit Screen
    Create the GET page and POST handler for editing an existing book from `/admin/books/{id}/edit`. Load the current book state into the form and reuse the shared book-update service so edit behavior matches the API's full-replacement rules.
    VERIFICATION: 1) Existing books load into the edit form. 2) Valid edits update the book and redirect. 3) Missing books are handled with the chosen admin not-found behavior.

[ ] Add The Book Delete Handler
    Implement the CSRF-protected POST route that deletes a book from the admin UI. Use PRG and a flash message after success instead of rendering a direct POST success page.
    VERIFICATION: 1) Successful deletes remove the book and redirect. 2) Invalid CSRF submissions are rejected. 3) Missing books are handled gracefully.

[ ] Add The Authors List Page
    Create `/admin/authors` with pagination and search aligned to the JSON API author-search rules. Show enough data to identify each author without embedding unrelated book lists.
    VERIFICATION: 1) The page renders paginated authors. 2) Search is case-insensitive contains match over author names. 3) Sorting defaults to name ascending.

[ ] Add The Author Create Screen
    Create the GET page and POST handler for adding a new author from the admin UI. Reuse the shared standalone author-create service, show inline validation or conflict feedback on failure, and use PRG plus a flash message on success.
    VERIFICATION: 1) Unique authors can be created from the UI. 2) Duplicate normalized names are rejected with useful feedback. 3) Success redirects with a flash message.

[ ] Add The Author Edit Screen
    Create the GET page and POST handler for editing an existing author. Reuse the shared standalone author-update service so collision behavior and not-found behavior stay aligned with the JSON API.
    VERIFICATION: 1) Existing authors can be edited. 2) Missing authors are handled correctly. 3) Rename collisions are shown as useful form feedback.

[ ] Add The Author Delete Handler
    Implement the CSRF-protected POST route that deletes an author from the admin UI by calling the shared standalone author-delete service. Show the invariant failure clearly when deleting an author would orphan a book.
    VERIFICATION: 1) Safe deletions succeed and redirect. 2) Unsafe deletions show an error. 3) Invalid CSRF submissions are rejected.

[ ] Add PRG And Inline-Validation Checks For Book And Author Pages
    Walk through the create and edit flows for books and authors and make sure every successful POST redirects and every failed POST re-renders the same page with inline Bootstrap validation markup. Fix template or handler inconsistencies before moving on.
    VERIFICATION: 1) Successful POSTs use PRG. 2) Failed POSTs stay on the form page. 3) Inline validation appears next to the correct fields.

[ ] Add Accessibility Checks To The Book And Author Screens
    Review the book and author templates for labels, button text, table headers, link text, breadcrumbs, and mobile layout. Add any missing accessibility attributes now so later screens can copy the corrected patterns.
    VERIFICATION: 1) Form fields and tables are labeled clearly. 2) Buttons and links have unambiguous text. 3) The screens remain usable on narrow displays.

## Phase 14: Build The Admin User, API Key, And Audit Screens

[ ] Add The Admin Users List Page
    Create `/admin/admins` with pagination, search, and safe columns such as username and `must_change_password` status. Do not expose password hashes, JWT data, or internal verifier material anywhere on the page.
    VERIFICATION: 1) The page renders paginated admin rows. 2) Search follows normalized username semantics. 3) Sensitive fields are not shown.

[ ] Add The Admin User Create Screen
    Create the GET page and POST handler for creating another admin from the UI. Reuse the shared admin-create service so temporary-password and `must_change_password` behavior stay consistent everywhere.
    VERIFICATION: 1) New admins can be created from the UI. 2) Username collisions are rejected. 3) Success redirects with a flash message.

[ ] Add The Admin User Password-Reset Screen
    Create the GET page and POST handler used when one admin resets another admin's password. Reuse the shared admin-set password service so password policy, forced change, and session invalidation stay consistent.
    VERIFICATION: 1) The reset form enforces the shared password policy. 2) Successful reset forces the target admin to change password on next login. 3) Old sessions for the target admin stop working.

[ ] Add The Admin User Delete Handler
    Implement the CSRF-protected POST route that deletes another admin by calling the shared admin-delete service. Surface the "cannot delete yourself" and "cannot delete the last admin" rules clearly in the UI.
    VERIFICATION: 1) Self-delete is blocked. 2) Last-admin deletion is blocked. 3) Valid deletes redirect with a flash message.

[ ] Add The API Keys List Page
    Create `/admin/api-keys` with pagination and columns for label, key prefix, creator, created time, last used time, and revoked state. Keep revoked keys visible so operators can inspect historical key activity.
    VERIFICATION: 1) The page renders the required API key metadata. 2) Revoked keys remain visible. 3) Raw secrets are never shown on the list page.

[ ] Add The API Key Create Screen
    Create the GET page and POST handler for creating a new API key from the UI. After successful creation, show the full secret exactly once on a dedicated success page or redirect target and make sure reload does not reveal it again.
    VERIFICATION: 1) The admin can create a new key from the UI. 2) The full secret is visible exactly once. 3) Refreshing the page does not reveal the secret again.

[ ] Add The API Key Revoke Handler
    Implement the CSRF-protected POST route that revokes an API key by calling the shared revoke service. Use PRG and a flash message after success.
    VERIFICATION: 1) Revoking a key marks it revoked. 2) The key remains visible in admin listings. 3) The key no longer authenticates API requests.

[ ] Add The API Key Rotate Handler
    Implement the CSRF-protected POST route that rotates an API key by calling the shared rotate service. After success, show the new raw secret exactly once and make sure the old key stops working immediately.
    VERIFICATION: 1) Rotation revokes the old key and creates a new row. 2) The new raw secret is shown exactly once. 3) The old key can no longer authenticate requests.

[ ] Add The Audit-Log Page
    Create the read-only `/admin/audit-log` page with newest-first ordering, pagination, and search/filter inputs. Render safe metadata only, and make it obvious that this page is for inspection rather than mutation.
    VERIFICATION: 1) The page renders audit rows newest first. 2) Pagination and search work together. 3) The page contains no mutation controls.

[ ] Add Audit Logging To Every Admin Mutation Flow
    Call the shared audit writer from successful admin book, author, admin-user, and API-key mutation handlers. Include acting admin id, action type, target entity, target id when available, and only safe metadata.
    VERIFICATION: 1) Each successful admin mutation writes one audit-log row. 2) The row records acting admin identity and target entity data. 3) Full secrets are never written into audit metadata.

[ ] Add Accessibility Checks To The Remaining Admin Screens
    Review the admin-user, API-key, and audit-log templates for labels, headings, table semantics, button text, focus order, and mobile layout. Fix the patterns now before Playwright and Helen review them later.
    VERIFICATION: 1) Tables have clear headers. 2) Forms and buttons have clear text. 3) The screens remain usable on narrow displays.

## Phase 15: Package And Document The Service

[ ] Add The Production Dockerfile
    Create a multi-stage `Dockerfile` that builds the workspace in one stage and runs the compiled server in a smaller runtime stage. Do not ship build tools or the full Rust toolchain in the final image.
    VERIFICATION: 1) `docker build` succeeds. 2) The final image can run the service. 3) The image clearly uses multiple stages.

[ ] Add `docker-compose.yml`
    Create a compose file for local execution that wires the service to a SQLite database path, exposes the HTTP port, and supplies the required environment variables. Keep the configuration simple enough for a junior developer to start the app with one command.
    VERIFICATION: 1) `docker compose up` starts the service. 2) The service answers `/healthz` in the compose environment. 3) The compose file shows where required env vars come from.

[ ] Add `.dockerignore`
    Create `.dockerignore` so `target/`, local SQLite files, git metadata, editor files, and other unnecessary artifacts stay out of the Docker build context. Keep the build context small and predictable.
    VERIFICATION: 1) `.dockerignore` exists. 2) Large local artifacts are excluded from the build context. 3) `docker build` still succeeds after adding it.

[ ] Add Docker Test Helper Scripts
    Create small scripts under `scripts/` that create a fresh test database path, start the Dockerized service, and clean the test database afterward. These scripts will make the endpoint-testing and UI-testing phases repeatable.
    VERIFICATION: 1) The helper scripts exist. 2) They create and clean a fresh test database path. 3) Another developer can tell how to use them from the script names or comments.

[ ] Update `README.md` With Real Setup And Run Instructions
    Expand the README so it documents all environment variables, local `cargo` commands, Docker commands, bootstrap-admin behavior, the public docs paths, and the main testing commands. Do not leave the README as a skeleton once real code exists.
    VERIFICATION: 1) The README documents every required env var. 2) The README explains local and Docker startup. 3) The README includes the chosen docs UI path and OpenAPI path.

[ ] Update `LAYOUT.md` To Match The Actual Structure
    Revisit `LAYOUT.md` after the real files and directories exist and make sure it matches the codebase that was actually built, not the original guess from Phase 1. Mention the major modules inside each crate if that helps a new contributor navigate.
    VERIFICATION: 1) `LAYOUT.md` lists the actual crates and directories. 2) It does not mention directories that were never created. 3) A new contributor could use it to find the main code areas quickly.

[ ] Run A Dependency-Hygiene Pass
    Review the dependency graph with `cargo update -n --verbose`, `cargo tree`, `cargo machete`, and `cargo audit`, and use `cargo bloat` if the image looks larger than expected. Remove unused crates, trim obvious feature bloat, and note any acceptable audit exceptions.
    VERIFICATION: 1) The dependency review commands were run. 2) Unused dependencies were removed or justified. 3) Any remaining audit issues are explicitly understood instead of ignored.

## Phase 16: Test, Review, And Verify In Docker

[ ] Run `cargo fmt`
    Format the entire workspace before running the final verification passes. This keeps later review findings focused on behavior and structure instead of formatting noise.
    VERIFICATION: 1) `cargo fmt --all` succeeds. 2) The working tree contains no unformatted Rust files. 3) No manual formatting cleanup remains.

[ ] Run `cargo check --workspace`
    Compile the full workspace and fix every compiler warning or error instead of suppressing it. Do not move on until the workspace builds cleanly.
    VERIFICATION: 1) `cargo check --workspace` succeeds. 2) The build is warning-free. 3) No `#[allow(...)]` or similar suppression was added just to get green output.

[ ] Run `cargo clippy --workspace --all-targets`
    Run Clippy across the entire workspace and fix the real issues it reports. Prefer code changes over suppressions unless there is a strong documented reason to keep a lint exception.
    VERIFICATION: 1) `cargo clippy --workspace --all-targets` succeeds. 2) Real lint issues were fixed. 3) Any remaining exceptions are rare and justified explicitly.

[ ] Run `cargo test --workspace`
    Run the complete unit and integration test suite for the workspace. Fix flaky or order-dependent tests instead of rerunning until they happen to pass.
    VERIFICATION: 1) `cargo test --workspace` succeeds. 2) The tests pass from a clean run. 3) No test depends on execution order or leftover database state.

[ ] Run The Project Skill Inventory Script
    Before review agents are spawned, run `bash .agents/skills/rust-service-review-workflow/scripts/list_project_skills.sh` and capture its output. This is required by the review-workflow skill before Thomas, Beck, or Helen are invoked.
    VERIFICATION: 1) The skill-inventory script was run successfully. 2) Its output is available for review-agent prompts. 3) The review step is using the current project skill list, not memory.

[ ] Ask Thomas And Beck To Review The Recent Changes
    Spawn review agents named Thomas and Beck using the review-workflow skill instructions, give them the current skill inventory output, and have them review the changed code only. Thomas should focus on adversarial Rust review and Beck should focus on test coverage.
    VERIFICATION: 1) Thomas was asked to review the recent changed code only. 2) Beck was asked to review the recent changed code only. 3) Both prompts include the current project skill inventory.

[ ] Ask Helen To Review The UI Changes
    Spawn Helen after the admin UI work is in place and give her the current skill inventory output. Ask her to review only the changed UI templates, styles, and related handlers for accessibility and UI clarity issues.
    VERIFICATION: 1) Helen was asked to review the recent UI changes only. 2) Her prompt includes the current project skill inventory. 3) The request explicitly asks for accessibility findings.

[ ] Fix Review Findings And Re-Run Affected Checks
    Wait for Thomas, Beck, and Helen, then fix any valid findings they report. After each fix, rerun the smallest relevant verification command first and rerun broader workspace checks before final closeout.
    VERIFICATION: 1) Review findings were either fixed or explicitly explained. 2) Affected tests and checks were rerun after fixes. 3) The workspace is still green after incorporating review feedback.

[ ] Start Docker For Endpoint Verification
    Use the helper scripts or direct Docker commands to launch the service in Docker against a fresh test database. Make sure the service is fully up before hitting endpoints.
    VERIFICATION: 1) The Dockerized service starts against a fresh test database. 2) The health endpoint responds in the test environment. 3) The test database path is separate from development data.

[ ] Fetch The OpenAPI Document And Build The Endpoint Checklist
    Download `/v1/openapi.json` from the running Dockerized service and turn it into the checklist of endpoints that must be exercised. Use this document as the source of truth so endpoint testing does not accidentally skip a route.
    VERIFICATION: 1) `/v1/openapi.json` is reachable in Docker. 2) The OpenAPI document parses successfully. 3) Every documented `/v1` route appears on the test checklist.

[ ] Exercise Every JSON API Endpoint From Outside Docker
    Use `curl` or a small Python script to test every documented `/v1` endpoint, including auth failure, auth success, validation failure, not found, conflict, pagination, search, book writes, author writes, and association changes. Also verify that API-key usage updates `last_used_at` where expected.
    VERIFICATION: 1) Every documented `/v1` endpoint was exercised. 2) Observed status codes and response shapes match the spec. 3) Successful API-key use updates `last_used_at` and revoked keys fail.

[ ] Stop Docker And Clean The Endpoint-Test Database
    Shut down the Dockerized service used for endpoint testing and remove the fresh test database so the next test run starts clean. Do not leave test data behind that could hide order-dependent failures.
    VERIFICATION: 1) The endpoint-test container or compose stack is stopped. 2) The endpoint-test database file is removed. 3) A future test run would start from a clean database.

[ ] Start Docker For UI Verification
    Launch the service in Docker again against a separate fresh test database dedicated to UI testing. Confirm the login page loads before running browser automation.
    VERIFICATION: 1) The Dockerized service starts for UI testing. 2) `/admin/login` is reachable. 3) The UI-test database is fresh and separate from the endpoint-test database.

[ ] Run Playwright Through The Changed Admin Flows
    Use Playwright to exercise login, forced password change, logout, flash messages, books pages, authors pages, admin-user pages, API-key display-once behavior, the audit-log page, and CSRF-protected mutations. Cover both success and validation-failure paths for the changed UI.
    VERIFICATION: 1) Every changed admin page and action is exercised in the browser. 2) PRG, inline validation, flash messages, and display-once API-key behavior all work. 3) Accessibility-sensitive form flows were exercised, not skipped.

[ ] Stop Docker And Clean The UI-Test Database
    Shut down the Dockerized service used for UI verification and remove the UI test database. Leave the repository in a clean state for the next run or for handoff to another developer.
    VERIFICATION: 1) The UI-test container or compose stack is stopped. 2) The UI-test database file is removed. 3) No leftover UI-test state remains on disk.

[ ] Run Final Checks And Sync The Docs One Last Time
    After Docker verification and review fixes are complete, rerun the final workspace checks and make one last pass over `README.md` and `LAYOUT.md` so they match the finished code. This is the last gate before calling the project complete.
    VERIFICATION: 1) `cargo check --workspace`, `cargo clippy --workspace --all-targets`, and `cargo test --workspace` all pass after the final fixes. 2) `README.md` and `LAYOUT.md` match the finished codebase. 3) No known review or test failure remains open.
