# Bookstore Service

Rust workspace for a bookstore backend built with Axum, Tokio, SQLx, and SQLite. It exposes a JSON API secured by bearer API keys and a server-side rendered admin site at `/admin` secured by JWT cookies.

The admin migration seeds one account:

- Username: `test`
- Password: `test`
- First login always redirects to a required password change form

## Workspace

- `bookstore-domain`: pure domain models, validation, and ports
- `bookstore-application`: use-case orchestration and business rules
- `bookstore-infra-sqlite`: SQLx repositories and Argon2 password hashing
- `bookstore-web`: Axum routes, JSON DTOs, JWT cookie auth, and SSR admin pages
- `bookstore-server`: config, tracing, migrations, and the executable server

Running the workspace root binary prints a warning so the intended package is explicit:

```bash
cargo run -p bookstore-server
```

## JSON API

Every API endpoint requires:

```http
Authorization: Bearer <uuid>
```

Supported routes:

- `GET /books`
- `GET /books/{id}`
- `POST /books`
- `PUT /books`
- `DELETE /books/{id}`
- `GET /authors`
- `GET /authors/{id}`
- `POST /authors`
- `PUT /authors`
- `DELETE /authors/{id}`
- `GET /books_by_author/{author_id}`
- `POST /books_by_author`
- `DELETE /books_by_author/{author_id}/{book_id}`
- `GET /books_by_tag/{tag}`
- `POST /books_by_tag`
- `DELETE /books_by_tag/{book_id}/{tag_id}`

No API keys are seeded by migrations. Create one manually for local use, for example:

```sql
INSERT INTO api_keys (key) VALUES ('11111111-1111-1111-1111-111111111111');
```

## Admin Site

- `GET /admin/login`: login form
- `POST /admin/login`: authenticate an admin
- `POST /admin/logout`: clear the admin cookie
- `GET /admin/change-password`: forced password-change form when required
- `POST /admin/change-password`: update the current admin password
- `GET /admin/books`: list books
- `GET|POST /admin/books/new`: create a book
- `GET|POST /admin/books/{id}`: edit a book
- `POST /admin/books/{id}/delete`: delete a book
- `GET|POST /admin/authors`: list and create authors
- `GET|POST /admin/authors/{id}`: edit an author
- `POST /admin/authors/{id}/delete`: delete an author
- `GET|POST /admin/admins`: list and create admins
- `GET|POST /admin/admins/{id}`: edit an admin
- `POST /admin/admins/{id}/delete`: delete an admin, except the current admin cannot delete themself

Books can be associated and dissociated with authors and tags from the book editor page. Tags are normalized to lowercase and auto-created if they do not already exist.

## Configuration

Configuration is loaded from environment variables and supports `dotenvy`, so a local `.env` file works automatically.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `BOOKSTORE_BIND_ADDR` | No | `0.0.0.0:3000` | Socket address used by the Axum server. |
| `BOOKSTORE_DATABASE_URL` | No | `sqlite://data/bookstore.db` | SQLx SQLite connection string. |
| `BOOKSTORE_DATABASE_MAX_CONNECTIONS` | No | `5` | Maximum number of SQLx pool connections. |
| `BOOKSTORE_JWT_SECRET` | Yes | None | Secret used to sign admin JWT cookies. Set a unique value outside source control. |
| `BOOKSTORE_ADMIN_COOKIE_NAME` | No | `bookstore_admin` | Browser cookie name used for the admin JWT. |
| `BOOKSTORE_JWT_TTL_SECONDS` | No | `86400` | Lifetime of the admin JWT cookie in seconds. |
| `BOOKSTORE_SECURE_COOKIES` | No | `false` | Set to `true` behind HTTPS so the admin cookie is marked `Secure`. |
| `RUST_LOG` | No | `info` | Tracing filter. Example: `RUST_LOG=info,bookstore_server=debug,bookstore_web=debug`. |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | No | None | OTLP endpoint used to export OpenTelemetry spans. When unset, OTEL export is disabled. |
| `OTEL_SERVICE_NAME` | No | `bookstore-server` | Service name attached to exported OpenTelemetry spans. |

## Local Development

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo run -p bookstore-server
```

The default local server URL is `http://127.0.0.1:3000`.

## Docker

Build and run with Compose:

```bash
cp .env.example .env
# edit BOOKSTORE_JWT_SECRET in .env
docker compose up --build
```

The container stores SQLite data in `/app/data/bookstore.db`. The compose file mounts `./data` into that directory so local data survives container restarts.
