# First Try - SQL

We requested that the LLM use SQLX and generate migrations. It appears to have done so. Let's look at `migrations/001_init.sql`.

All of the requested tables are present, and appropriate indices are created. Very nice! However, take a look at:

```sql
CREATE TABLE books (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    sub_title TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    isbn TEXT NOT NULL DEFAULT ''
);
```

There's nothing *wrong* with this, but the LLM has missed an important trick. If your migrations are accidentally run twice, there's
no "IF EXISTS" clause to prevent the task from crashing on startup as it attempts to re-apply a migration (this can be particularly important during debugging). The same mistake applies to the `INSERT` statements; if the record already exists, the migration will fail:

```sql
INSERT INTO admins (username, password_hash)
VALUES (
    'test',
    '$argon2id$v=19$m=19456,t=2,p=1$Ym9va3N0b3JlLXNlZWQtMDE$OYdc9cHWs2uGYUamgIZ46Empp9GxRah8zid4rmzSiPs'
);
```

And, hidden down at the bottom, there's a problem:

```sql
INSERT INTO api_keys (key) VALUES ('11111111-1111-1111-1111-111111111111');
```

We *didn't* ask for a test API key. However, we didn't *tell it not to make one*, either. If we hadn't been paying attention, we could have started the service with a live test API-key - and the API key is embedded in the source code. (We *did* ask for the seed admin account, with the assumption being that we'd change the password after setup - so that one is on us).

## Lessons Learned

So from examining the SQL, it's clear that we need to incorporate the following lessions:

- SQL migrations must be idempotent, running them twice must be safe (not fail or erase existing data).
- Do not insert any test API keys or logins as part of the migration unless explicitly instructed.
- If you do insert any explicit logins (such as a seed for an admin page), changing the password on first login must be required.
- Do not store secrets in source files, including database migrations.
