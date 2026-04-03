# Updating the Plan

In a real environment, this is where:

* You have some discussions with the team.
* You read the answers/decisions you documented and decide how to apply them (and probably change some).
* You learn about any company policies that affect these answers - and should have been incorporated to begin with.

That's normal - that's how designs evolve.

In this case, we're going to be a little lazy (dangerous, I know - but I don't think you want to watch
a class featuring meetings). So we ask Codex to do it for us:

> Please read PLAN.md. We want to create a new file named PLAN2.md. The new file starts as a copy of PLAN.md. Then, for each item in the "# Decisions" section - incorporate that into the main plan, and remove the item from the decisions list. Retain the original text when it is not explicitly overridden. The new PLAN2 file should incorporate all of the decisions.

This yielded a 230 line plan:

```markdown
# bookstore service

create a service to manage the back-end of a bookstore. include an admin page for editing the stored data.

## platform

use: rust, axum, tokio and sqlx. for the database, use sqlite. include sqlx migrations.

- use a real rust workspace from the start, but keep it minimal with one binary crate for the axum service and one library crate for shared domain/data-access logic.
- serve both the json api and the server-rendered `/admin` site from the same axum binary.
- place json api routes under `/v1`, while leaving `/admin` and `/healthz` unversioned.
- publish a versioned openapi definition for the json api using `utoipa`, with routes such as `/v1/openapi.json` and a versioned api docs ui path.
- expose the versioned openapi json and api docs ui publicly without requiring an api key or admin login.
- expose a simple unauthenticated `/healthz` endpoint, but do not add a broader public operational surface in the initial version.
- make `/healthz` verify database connectivity in addition to process liveness.
- start with an empty bookstore except for the required bootstrap admin account; do not add sample catalog data in the initial version.
- create a dockerfile and minimize image size.
- create a docker compose file for local execution.
- implement book/detail/list and admin list queries to avoid n+1 query patterns for related authors and tags by keeping related-data loading to bounded query counts rather than per-row follow-up queries.

## database

table: books
- `id` (bigint, primary key, database-generated)
- `title` (string, required, non-empty after trimming whitespace)
- `subtitle` (string, optional)
- `description` (text, optional)
- `isbn` (text, optional, not unique)

table: authors
- `id` (bigint, primary key, database-generated)
- `name` (string, stored in a readable display form)
- `normalized_name` (string, unique, used for case-insensitive/whitespace-normalized matching and lookup)

table: book_authors
- `book_id` (references `books`)
- `author_id` (references `authors`)
- foreign keys must be enforced.
- the pair (`book_id`, `author_id`) must be unique.
- dependent rows must cascade-delete when the parent book or author is deleted.

table: tags
- `id` (bigint, primary key, database-generated)
- `tag` (string, unique normalized value, lowercase, single word)

table: book_tags
- `book_id` (references `books`)
- `tag_id` (references `tags`)
- foreign keys must be enforced.
- the pair (`book_id`, `tag_id`) must be unique.
- dependent rows must cascade-delete when the parent book or tag is deleted.

table: api_keys
- `id` (internal primary key)
- `label` (human-readable label)
- `key_prefix` (short display prefix)
- `key_hash` or verifier (persisted instead of the raw bearer secret)
- `created_at`
- `last_used_at`
- `revoked_at`
- `created_by_admin_id` (references `admins`)
- generate a strong opaque random bearer secret for one-time display in the admin ui; never store the full secret in the database.

table: admins
- `id` (bigint, primary key, database-generated)
- `username` (string, display form)
- `normalized_username` (string, unique, used for case-insensitive uniqueness and login)
- `password_hash` (argon2id)
- `must_change_password` (boolean)
- per-user revocation state sufficient to invalidate all existing admin sessions when that admin changes their password

table: audit_log
- `id` (primary key)
- `acting_admin_id` (references `admins`)
- `action_type`
- `target_entity_type`
- `target_entity_id` (nullable when not applicable)
- `created_at`
- `metadata` (small structured payload)
- never store raw secrets such as passwords, jwts, or full api keys in audit metadata.

database and data rules:
- use database-generated integer primary keys for books, authors, tags, and admins; do not allow callers to supply primary key values.
- normalize tags on write, enforce uniqueness on the normalized tag value, and reject tags that are not lowercase single-word values.
- automatically delete tags when they no longer have any associated books.
- require every persisted book to have at least one associated author.
- reject author deletions or book-author dissociations that would leave any existing book with zero associated authors.
- when inline book writes submit author names, reuse an existing author record on exact normalized-name match instead of always creating a new author row.
- match submitted author names case-insensitively after trimming and whitespace normalization, while preserving a readable display form for stored names.
- enforce uniqueness on a normalized author-name key so case/whitespace variants of the same author name cannot be stored as separate author records.
- if an author rename would collide with another existing normalized author name, return `409 conflict` rather than implicitly merging author records and their associations.
- enforce explicit maximum lengths on user-supplied text fields in v1. exact numeric limits remain to be finalized in a short follow-up pass before implementation begins.

## rust service

the rust service should expose the json api and the admin website from the same axum process.

### json api

authentication and general contract:
- json api routes require the standard `authorization: bearer <token>` header.
- api-key authentication is completely separate from admin jwt-cookie authentication; admin login does not grant implicit access to api-key-protected json endpoints.
- all api keys grant the same full access to the json api for now; do not introduce scoped keys in the initial version.
- use a consistent structured json error response shape rather than ad hoc endpoint-specific or plain-text error bodies.
- include field-level validation error details in structured error responses so clients can identify which input failed and why.
- use conventional json api success codes: `201 created` for successful creates, `200 ok` for successful updates, and `204 no content` for successful deletes.
- successful json api create operations should return the created resource in the response body.
- successful json api update operations should return the full updated resource in the response body.
- detail, update, and delete operations for missing books, authors, admins, api keys, and tags should consistently return `404 not found`.
- do not introduce human-readable slugs in v1; use numeric ids for books, authors, and admins, and normalized tag text only for tag routes.

endpoints:
- `get /v1/books` lists books in a paginated response envelope. each item is a summary containing at least `id`, `title`, `authors`, and `tags`.
- `get /v1/books/{id}` returns a single book as a combined record with its authors and tags.
- `post /v1/books` creates a book and may create or attach author/tag relationships inline.
- `put /v1/books/{id}` fully replaces a book. submitted scalar fields and submitted author/tag associations become the complete new state of the book.
- `delete /v1/books/{id}` deletes a book.
- `get /v1/authors` lists authors in a paginated response envelope.
- `get /v1/authors/{id}` returns author data only; related books are fetched separately.
- `post /v1/authors` creates an author and should return `409 conflict` when the normalized author name already exists.
- `put /v1/authors/{id}` updates an author and should return `409 conflict` if the rename would collide with another existing normalized author name.
- `delete /v1/authors/{id}` deletes an author only when doing so would not leave any book without an author.
- `get /v1/authors/{author_id}/books` returns the books for an existing author.
- `post /v1/books/{book_id}/authors/{author_id}` creates a book/author association.
- `delete /v1/books/{book_id}/authors/{author_id}` removes a book/author association when doing so would not violate the at-least-one-author invariant.
- `get /v1/tags` lists currently used tags.
- `get /v1/tags/{tag}/books` returns the books for an existing tag.
- `post /v1/books/{book_id}/tags/{tag}` creates a book/tag association.
- `delete /v1/books/{book_id}/tags/{tag}` deletes a book/tag association.

book request and response rules:
- `post /v1/books` and `put /v1/books/{id}` should accept author associations and tag associations inline so a book and its relationships can be created or updated atomically; separate association endpoints remain available for targeted edits.
- book create/update requests should accept a mixed `authors` array containing either existing-author references by id or new/existing-author references by name.
- if a book write references a non-existent author by id, return `404 not found`.
- inline book create/update requests may auto-create authors from submitted author names rather than requiring only pre-existing author ids.
- inline book writes silently reuse an existing matching author only in the book-write convenience flow; standalone `post /v1/authors` still returns `409 conflict` on duplicates.
- inline book create/update requests should accept raw tag strings, normalize them, and create or reuse tag records automatically.
- reject book write payloads that include the same author more than once, whether duplicated by id, by repeated name, or by a mixed id/name reference to the same normalized author.
- reject book write payloads that include duplicate tags after normalization rather than silently deduplicating them.
- book titles must be non-empty after trimming whitespace.
- `subtitle` and `description` are optional fields rather than required fields on every book record.
- isbn values may be missing and are not unique.
- author order is not modeled as meaningful data in v1.

list, search, ordering, and pagination rules:
- paginate api list endpoints from the start rather than returning unbounded full collections.
- use simple `page` and `per_page` pagination semantics rather than cursor-based pagination.
- use `per_page = 25` as the default page size.
- enforce a maximum `per_page` value of `100`.
- reject invalid pagination parameters such as `page < 1` or `per_page > 100` with structured validation errors instead of silently clamping them.
- paginated json list endpoints should return a response envelope containing `items` plus pagination metadata.
- include an exact `total` item count in paginated json list responses.
- define stable default sort orders: books by title ascending, authors by name ascending, and tags by normalized tag value ascending.
- expose basic search/filtering on json api list endpoints.
- `get /v1/books` must support a case-insensitive contains-match search across title, subtitle, isbn, and associated author names.
- `get /v1/authors` must support a case-insensitive contains-match search over author names.
- keep admin search semantics aligned with the json api rather than introducing separate fuzzy or admin-only matching rules.

related-resource and payload details:
- use resource-oriented read routes such as `get /v1/authors/{author_id}/books` and `get /v1/tags/{tag}/books` instead of legacy `books_by_*` endpoints.
- `get /v1/authors/{id}/books` and `get /v1/tags/{tag}/books` should return `404 not found` when the parent author or tag does not exist.
- when the parent author or tag exists but has zero matching books, return `200 ok` with an empty paginated `items` list.
- represent authors as arrays in both book summary and book detail responses, since books may have multiple associated authors.
- represent related authors in json responses as objects containing at least `id` and `name`, rather than as bare name strings.
- represent tags in book api payloads as arrays of normalized tag strings rather than internal tag ids.
- return authors within book responses sorted by author name ascending and tags sorted alphabetically.
- `get /v1/tags` should return tag objects containing the normalized tag value and associated `book_count`, rather than bare strings.

### admin website

the service should also expose an admin website with the root `/admin`.

- the admin site is server-side rendered.
- implement the admin site with dedicated ssr handlers that call shared service/domain code directly, rather than routing admin actions through the public json api.
- access to the admin site requires login with a user from the `admins` table.
- use jwts for access control and store them in browser-only cookies.
- keep admin authentication as jwts stored in browser-only cookies, with per-user revocation checks backed by database state rather than a separate server-side session store.
- invalidate all existing admin sessions for a user immediately when that admin changes their password.
- use a fixed expiration for admin jwt sessions rather than a sliding-expiration model.
- set the fixed admin jwt session lifetime to 8 hours.
- issue a persistent admin auth cookie that remains valid for the fixed 8-hour session lifetime rather than a browser-session-only cookie.
- use `samesite=lax` for the admin authentication cookie.
- assume https in production and set admin authentication cookies as `secure` there, while allowing relaxed non-`secure` cookies for local development/testing without tls.
- protect cookie-authenticated admin form submissions and mutations with explicit csrf defenses rather than relying only on cookie attributes.
- implement admin csrf protection with a stateless double-submit token pattern rather than introducing a server-side session store just for csrf state.
- build the server-rendered admin site with bootstrap 5.
- on validation failure, re-render the same page with inline field errors using bootstrap validation display patterns while preserving submitted non-password values.
- server-rendered admin mutations should use normal html form `post` submissions to dedicated admin routes rather than method overrides to mimic json api verbs.
- on successful admin form submissions, use post/redirect/get rather than rendering success directly from the `post` response.
- use one-time flash messages after successful prg redirects for admin actions such as create, update, delete, password change, and api key generation/revocation.
- provide an explicit logout action via a csrf-protected `post /admin/logout` route that clears the admin auth cookie immediately.
- add basic throttling/rate limiting for repeated failed admin login attempts.
- after 5 failed login attempts within 15 minutes, impose a 15-minute lockout.

admin capabilities and ui scope:
- create crud editors for books, authors, admin users, and api keys.
- do not let admins delete themselves.
- prevent deletion of the last remaining admin account.
- use a single undifferentiated admin role for now; any admin may manage books, authors, admin users, and api keys.
- manage tags only indirectly through book editing and book/tag association flows rather than through a standalone tag crud admin screen.
- on the books page, allow association and dissociation with authors and tags.
- include a read-only audit log page in the admin site, with pagination and search sufficient for operators to inspect recorded admin actions.
- include basic search/filter inputs on admin list pages from the first version rather than shipping only pagination and sorting.
- admin list views should paginate from the start.
- use stable default sort orders for admin list views, with admins sorted by username ascending and audit-log entries by newest first.

admin user lifecycle:
- treat admin usernames case-insensitively for uniqueness and login by using a normalized lookup key.
- replacement and admin-set passwords must be at least 12 characters and contain at least one uppercase letter plus at least one symbol or digit.
- add an explicit `must_change_password` boolean on admin records rather than inferring first-use password rotation from seeded state or a specific stored hash.
- when an admin creates another admin, they set a temporary password and the new admin is forced to change it on first login.
- after successful login for an admin flagged with `must_change_password`, immediately redirect them to a mandatory password-change page and block access to the rest of `/admin` until the change is completed.
- after a forced password change succeeds, keep the admin logged in by issuing a fresh jwt and redirect them into the admin ui.
- store admin passwords using argon2id.

bootstrap admin behavior:
- ensure the initial admin account exists in all environments, but source its initial password from an environment variable when the admin account does not yet exist.
- source the bootstrap admin username from configuration rather than hard-coding a fixed published username.
- keep the forced password-change requirement for the bootstrap admin and do not publish a universal default password.
- if no admin account exists and the required bootstrap admin password environment variable is missing, service startup must fail hard rather than inventing a fallback password.
- honor bootstrap admin username/password configuration only when no admin account exists yet; later startups must not mutate an existing admin from environment variables.

### api keys and auditability

- add api key management to the admin site so keys can be created, rotated, revoked, and inspected operationally rather than existing only through migrations.
- generate strong opaque random bearer secrets for api keys rather than uuid-shaped tokens.
- persist only a verifier/hash plus supporting metadata in the database rather than storing raw bearer keys.
- include operational metadata for each key, including a human label, short key prefix, `created_at`, `last_used_at`, `revoked_at`, and the creating admin identity.
- display a newly generated api key exactly once at creation time and never allow the full secret to be retrieved again from the admin ui.
- rotating a key means revoking the old key and minting a brand-new key record, not replacing the secret in place on an existing record.
- update `last_used_at` when an api key is used successfully.
- add an append-only audit log for sensitive admin actions such as admin creation/deletion, password changes, and api key creation/revocation.
- record all admin-initiated mutations, including book, author, admin-user, tag-association, and api-key changes, not only narrowly security-sensitive operations.
```

Now *that* is a spec... and at 239 lines, it's quite likely to suffer some "drift" during round after round
of implementation and compaction.

Let's try and improve that.

