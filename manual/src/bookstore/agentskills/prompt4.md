# Grilling Time

After making sure PLAN.md is in place, I fire up Codex and type `$grill-me`. I then answer a barrage of
questions such as this one:

![](../book3-roast.png)

After **112 questions**, a LOT of additional clarification has been added. This really is a *great* process for
cleaning up your specifications. It's also time consuming - but finding out that you forgot to hash
some secrets could be much more time consuming later!

It's also revealing that there were so many questions. What *seems* like a simple service - really isn't.
Writing by hand, we'd encounter similar questions as we iterate towards production.

It's also worth noting that if you are integrating with an existing ecosystem --- a lot of these should
be *policy* not new to your prompt.

> It's also worth a note of caution. It's *really* easy to keep saying "yes" to recommended options. Make sure you read them enough to know what you're asking for!

And finally: **We really are asking for too much in one go**. Building an entire service, back-end and front-end in a single prompt is a little crazy. The grilling tool will help keep you honest. If you're 85 questions in and starting to wonder if you accidentally signed up for the state bar exam... you probably need to think about reducing your scope, and iterating in smaller chunks. (More on that, later)

Here's the *huge* decisions list:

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

# DECISIONS

- Workspace shape: use a real Rust workspace from the start, but keep it minimal with one binary crate for the Axum service and one library crate for shared domain/data-access logic.
- Deployment shape: serve both the JSON API and the server-rendered `/admin` site from the same Axum binary.
- Presentation boundary: implement the admin site with dedicated SSR handlers that call shared service/domain code directly, rather than routing admin actions through the public JSON API.
- Auth boundary: keep admin JWT-cookie authentication completely separate from API-key authentication; admin login does not grant implicit access to API-key-protected JSON endpoints.
- Operations: add API key management to the admin site so keys can be created, rotated, revoked, and inspected operationally rather than existing only through migrations.
- API key storage: harden API key handling by generating a key for one-time display in the admin UI and persisting only a verifier/hash plus supporting metadata in the database, rather than storing raw bearer keys.
- API key records: include operational metadata for each key, including a human label, short key prefix, `created_at`, `last_used_at`, `revoked_at`, and the creating admin identity.
- API credential format: use a strong opaque random bearer secret for API keys rather than a UUID-shaped token, with a separate internal record identity and display prefix.
- Admin password policy: add an explicit `must_change_password` boolean on admin records rather than inferring first-use password rotation from seeded state or a specific stored hash.
- Session revocation: invalidate all existing admin sessions for a user immediately when that admin changes their password.
- Admin session model: keep admin authentication as JWTs stored in browser-only cookies, with per-user revocation checks backed by database state rather than a separate server-side session store.
- Identifier strategy: use database-generated integer primary keys for books, authors, tags, and admins; do not allow callers to supply primary key values.
- Tag policy: normalize tags on write, enforce uniqueness on the normalized tag value, and reject tags that are not lowercase single-word values.
- Relational integrity: enforce foreign keys and composite uniqueness on `book_authors` and `book_tags` so the same book-author or book-tag association cannot exist more than once.
- Delete semantics: deleting a book, author, or tag should cascade-delete dependent join-table rows automatically rather than requiring manual association cleanup first.
- Tag lifecycle: automatically delete tags when they no longer have any associated books.
- ISBN policy: allow books to have missing ISBN values and do not enforce uniqueness on ISBN.
- Book author policy: require every persisted book to have at least one associated author.
- Book write shape: `POST /books` and `PUT /books` should accept author associations and tag associations inline so a book and its relationships can be created or updated atomically; separate association endpoints remain available for targeted edits.
- Book update semantics: `PUT /books` is a full-replacement operation, where submitted scalar fields and submitted author/tag associations become the complete new state of the book.
- Tag write behavior: inline book create/update requests should accept raw tag strings, normalize them, and create or reuse tag records automatically.
- Author write behavior: inline book create/update requests may auto-create authors from submitted author names rather than requiring only pre-existing author IDs.
- Author deduplication: when inline book writes submit author names, reuse an existing author record on exact normalized-name match instead of always creating a new author row.
- Author matching: match submitted author names case-insensitively after trimming and whitespace normalization, while preserving a readable display form for stored names.
- Author uniqueness: enforce uniqueness on a normalized author-name key so case/whitespace variants of the same author name cannot be stored as separate author records.
- Invariant enforcement: reject author deletions or book-author dissociations that would leave any existing book with zero associated authors.
- Book response shape: represent authors as arrays in both book summary and book detail responses, since books may have multiple associated authors.
- Tag response shape: represent tags in book API payloads as arrays of normalized tag strings rather than internal tag IDs.
- Update route shape: correct update endpoints to path-identified resource routes such as `PUT /books/{id}` and `PUT /authors/{id}` instead of body-identified `PUT` requests to collection routes.
- Association route shape: correct association mutation endpoints to nested resource routes such as `POST /books/{book_id}/authors/{author_id}`, `DELETE /books/{book_id}/authors/{author_id}`, `POST /books/{book_id}/tags/{tag}`, and `DELETE /books/{book_id}/tags/{tag}`.
- Author create semantics: `POST /authors` should return `409 Conflict` when the normalized author name already exists; only inline book-write convenience flows silently reuse an existing matching author.
- Tag admin scope: manage tags only indirectly through book editing and book/tag association flows rather than through a standalone tag CRUD admin screen.
- Admin lifecycle safety: prevent deletion of the last remaining admin account in addition to preventing an admin from deleting their own account.
- Admin username policy: treat admin usernames case-insensitively for uniqueness and login by using a normalized lookup key.
- Admin password policy details: require replacement/admin passwords to be at least 12 characters and contain at least one uppercase letter plus at least one symbol or digit.
- Admin web security: protect cookie-authenticated admin form submissions and mutations with explicit CSRF defenses rather than relying only on cookie attributes.
- CSRF design: implement admin CSRF protection with a stateless double-submit token pattern rather than introducing a server-side session store just for CSRF state.
- Cookie transport policy: assume HTTPS in production and set admin authentication cookies as `Secure` there, while allowing relaxed non-`Secure` cookies for local development/testing without TLS.
- API auth header: correct API-key authentication to use the standard `Authorization: Bearer <token>` header rather than a nonstandard `Bearer: key` header.
- API error contract: use a consistent structured JSON error response shape rather than ad hoc endpoint-specific or plain-text error bodies.
- API validation detail: include field-level validation error details in structured error responses so clients can identify which input failed and why.
- Admin UI stack and validation UX: build the server-rendered admin site with Bootstrap 5, and on validation failure re-render the same page with inline field errors using Bootstrap's validation display patterns while preserving submitted non-password values.
- List endpoint scalability: paginate API list endpoints and corresponding admin list views from the start rather than returning unbounded full collections.
- Pagination model: use simple `page` and `per_page` pagination semantics rather than cursor-based pagination.
- List ordering: define stable default sort orders for paginated list endpoints and admin list views rather than leaving ordering unspecified.
- Admin discovery UX: include basic search/filter inputs on admin list pages from the first version rather than shipping only pagination and sorting.
- Search scope: expose basic search/filtering on JSON API list endpoints in addition to the admin UI.
- Book search behavior: support a case-insensitive contains-match search on `GET /books` across title, subtitle, ISBN, and associated author names.
- Author search behavior: support a case-insensitive contains-match search on `GET /authors` over author names.
- Admin authorization model: use a single undifferentiated admin role for now; any admin may manage books, authors, admin users, and API keys.
- API key authorization model: all API keys grant the same full access to the JSON API for now; do not introduce scoped keys in the initial version.
- Auditability: add an append-only audit log for sensitive admin actions such as admin creation/deletion, password changes, and API key creation/revocation.
- Audit log schema: each audit entry should capture the acting admin ID, action type, target entity type, target entity ID when applicable, timestamp, and a small structured metadata payload, while never storing raw secrets such as passwords, JWTs, or full API keys.
- Audit coverage: record all admin-initiated mutations, including book, author, admin-user, tag-association, and API-key changes, not only narrowly security-sensitive operations.
- Operational endpoints: expose a simple unauthenticated `/healthz` endpoint, but do not add a broader public operational surface in the initial version.
- Health check semantics: `/healthz` should verify database connectivity in addition to process liveness.
- API contract exposure: publish a versioned OpenAPI definition for the JSON API using `utoipa`, with versioned documentation routes such as `/v1/openapi.json` and a versioned API docs UI path.
- API versioning boundary: place JSON API routes under `/v1`, while leaving `/admin` and `/healthz` unversioned.
- Seed data: start with an empty bookstore except for the required seeded admin account; do not add sample catalog data in the initial version.
- Resource route shape: use resource-oriented read routes such as `GET /v1/authors/{author_id}/books` and `GET /v1/tags/{tag}/books` instead of legacy `books_by_*` read endpoints.
- Book field requirements: `subtitle` and `description` are optional fields rather than required fields on every book record.
- Book title validation: require book titles to be non-empty after trimming whitespace.
- Author response detail: represent related authors in JSON responses as objects containing at least `id` and `name`, rather than as bare name strings.
- Author detail shape: `GET /v1/authors/{id}` should return author data only; related books are fetched separately via `GET /v1/authors/{id}/books`.
- Admin onboarding: when an admin creates another admin, they set a temporary password and the new admin is forced to change it on first login.
- Audit log UI: include a read-only audit log page in the admin site, with pagination/search sufficient for operators to inspect recorded admin actions.
- API key reveal policy: display a newly generated API key exactly once at creation time and never allow the full secret to be retrieved again from the admin UI.
- API key rotation semantics: rotating a key means revoking the old key and minting a brand-new key record, not replacing the secret in place on an existing record.
- Admin session lifetime model: use a fixed expiration for admin JWT sessions rather than a sliding-expiration model.
- Admin session duration: set the fixed admin JWT session lifetime to 8 hours.
- Password hashing: store admin passwords using Argon2id.
- Admin mutation transport: server-rendered admin mutations should use normal HTML form `POST` submissions to dedicated admin routes rather than method overrides to mimic JSON API verbs.
- Admin form success flow: on successful admin form submissions, use Post/Redirect/Get rather than rendering success directly from the POST response.
- Author rename conflict handling: if an author rename would collide with another existing normalized author name, return `409 Conflict` rather than implicitly merging author records and their associations.
- Pagination response contract: paginated JSON list endpoints should return a response envelope containing items plus pagination metadata rather than a bare array.
- Pagination metadata detail: include an exact `total` item count in paginated JSON list responses.
- Tag API surface: add `GET /v1/tags` to list currently used tags, even though tags are not managed through standalone CRUD.
- Tag list response detail: `GET /v1/tags` should return tag objects containing the normalized tag value and associated `book_count`, rather than bare strings.
- Tag list ordering: sort `GET /v1/tags` by normalized tag value ascending by default.
- Forced password-change flow: after successful login for an admin flagged with `must_change_password`, immediately redirect them to a mandatory password-change page and block access to the rest of `/admin` until the change is completed.
- Post-change session behavior: after a forced password change succeeds, keep the admin logged in by issuing a fresh JWT and redirect them into the admin UI.
- Admin login protection: add basic throttling/rate limiting for repeated failed admin login attempts.
- Admin login throttling rule: after 5 failed login attempts within 15 minutes, impose a 15-minute lockout.
- API key activity tracking: update `last_used_at` when an API key is used successfully.
- Pagination default: use `per_page = 25` as the default page size for paginated list endpoints and admin list views.
- Pagination cap: enforce a maximum `per_page` value of `100`.
- Pagination validation: reject invalid pagination parameters such as `page < 1` or `per_page > 100` with structured validation errors instead of silently clamping them.
- Default sort orders: sort books by title ascending, authors by name ascending, admins by username ascending, and audit-log entries by newest first.
- Inline author payload shape: book create/update requests should accept a mixed `authors` array containing either existing-author references by ID or new/existing-author references by name.
- Inline author validation: reject book write payloads that include the same author more than once, whether duplicated by ID, by repeated name, or by a mixed ID/name reference to the same normalized author.
- Inline tag validation: reject book write payloads that include duplicate tags after normalization rather than silently deduplicating them.
- Book author ordering: author order is not modeled as meaningful data in v1.
- Related collection ordering: return authors within book responses sorted by author name ascending and tags sorted alphabetically.
- URL identifier policy: do not introduce human-readable slugs in v1; use numeric IDs for books, authors, and admins, and normalized tag text only for tag routes.
- Missing related-resource handling: if a book write references a non-existent author by ID, return `404 Not Found`.
- Not-found policy: detail, update, and delete operations for missing books, authors, admins, API keys, and tags should consistently return `404 Not Found`.
- Success status codes: use conventional JSON API success codes, with `201 Created` for successful creates, `200 OK` for successful updates, and `204 No Content` for successful deletes.
- Create response body: successful JSON API create operations should return the created resource in the response body.
- Update response body: successful JSON API update operations should return the full updated resource in the response body.
- Admin feedback UX: use one-time flash messages after successful PRG redirects for admin actions such as create, update, delete, password change, and API key generation/revocation.
- Admin logout: provide an explicit logout action via a CSRF-protected `POST /admin/logout` route that clears the admin auth cookie immediately.
- API docs access: expose the versioned OpenAPI JSON and API docs UI publicly without requiring an API key or admin login.
- Input size validation: enforce explicit maximum lengths on user-supplied text fields in v1. Exact numeric limits remain to be finalized before implementation if they are not set during the planning review.
- Validation-limit timing: keep the requirement for explicit maximum field lengths, but defer the exact numeric limits to a short follow-up pass before implementation begins.
- Seeded admin bootstrap: ensure the initial admin account exists in all environments, but source its initial password from an environment variable when the admin account does not yet exist; keep the forced password-change requirement, and do not publish a universal default password.
- Bootstrap admin safety: if no admin account exists and the required bootstrap admin password environment variable is missing, service startup must fail hard rather than inventing a fallback password.
- Bootstrap admin identity: source the bootstrap admin username from configuration rather than hard-coding a fixed published username.
- Bootstrap env application: honor bootstrap admin username/password configuration only when no admin account exists yet; later startups must not mutate an existing admin from environment variables.
- Parent-resource lookup semantics: `GET /v1/authors/{id}/books` and `GET /v1/tags/{tag}/books` should return `404 Not Found` when the parent author or tag does not exist.
- Empty-parent-collection semantics: when the parent author or tag exists but has zero matching books, return `200 OK` with an empty paginated items list.
- Admin search behavior: keep admin search semantics aligned with the JSON API rather than introducing separate fuzzy/admin-only matching rules.
- Admin cookie `SameSite` policy: use `SameSite=Lax` for the admin authentication cookie.
- Admin cookie persistence: issue a persistent admin auth cookie that remains valid for the fixed 8-hour session lifetime rather than a browser-session-only cookie.
- Query performance guardrail: implement book/detail/list and admin list queries to avoid N+1 query patterns for related authors and tags by keeping related-data loading to bounded query counts rather than per-row follow-up queries.
```

The number of answers is larger than the plan. That's actually a *very common* failure mode at this point.
If you're just "vibing" - going along with the flow, you might try to get a working enterprise service
in one paragraph. The prompt we used was a great start - but left a *huge* amount open to discussion.

So now let's use that to improve our prompt.
