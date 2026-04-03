# First Try

Let's start with a relatively detailed prompt. This is the sort of prompt I'd be able to give to a junior programmer who had taken my
classes, and expect something reasonable:

```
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
- `/books` (get) - list all books.
- `/books/{id}` (get) - get a book.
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
- Access to the `admin` site requires that you are logged in with a user from the `admins` table.
- Use a JWT for access control.
- In the migrations, seed `admin` with a login {username: `test`, password: `test`}.
- Create CRUD editors for books, authors and admin users.
- On the books page, allow association and dissociation with authors and tags.
```

That's quite a meaty prompt - it's close to a specification. Let's see how it goes. We'll run it in `plan` mode
and see what Codex asks:

The first question is reasonable - is it ok to do server-side rendering for the admin?

![](./book1q1.png)

The second question - where do we store the JWT - is another good one:

![](./book1q2.png)

The third question - how do we generate IDs:

![](./book1q3.png)

Should book objects include all data?

![](./book1q4.png)

Should admins be able to delete themselves?

![](./book1q5.png)

And with that - it generated a plan.

> I spent about 10 minutes writing the specifications. You can speed this up using templates, or specification generators; as we try to tame the agentic coding environment, I thought it best to remain specific.

I told it to implement it - let's see what we get!

> Remember: if you really don't like what you get, you can play the slot-machine again.
