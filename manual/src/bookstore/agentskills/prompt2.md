# Plan File and Grilling

Instead of directly typing out a huge specification into Codex (or your preferred agent), let's use our favorite text editor
to create a file - `PLAN.md`.

Digging back to the bookstore definition, our `PLAN.md` contains:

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
