CREATE TABLE books (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    sub_title TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    isbn TEXT NOT NULL DEFAULT ''
);

CREATE TABLE authors (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE book_authors (
    book_id INTEGER NOT NULL,
    author_id INTEGER NOT NULL,
    PRIMARY KEY (book_id, author_id),
    FOREIGN KEY (book_id) REFERENCES books (id) ON DELETE CASCADE,
    FOREIGN KEY (author_id) REFERENCES authors (id) ON DELETE CASCADE
);

CREATE INDEX idx_book_authors_author_id ON book_authors (author_id);

CREATE TABLE tags (
    id INTEGER PRIMARY KEY,
    tag TEXT NOT NULL UNIQUE,
    CHECK (tag = lower(tag)),
    CHECK (trim(tag) = tag),
    CHECK (instr(tag, ' ') = 0),
    CHECK (tag <> '')
);

CREATE TABLE book_tags (
    book_id INTEGER NOT NULL,
    tag_id INTEGER NOT NULL,
    PRIMARY KEY (book_id, tag_id),
    FOREIGN KEY (book_id) REFERENCES books (id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags (id) ON DELETE CASCADE
);

CREATE INDEX idx_book_tags_tag_id ON book_tags (tag_id);

CREATE TABLE api_keys (
    key TEXT PRIMARY KEY
);

CREATE TABLE admins (
    id INTEGER PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL
);

INSERT INTO api_keys (key)
VALUES ('11111111-1111-1111-1111-111111111111');

INSERT INTO admins (username, password_hash)
VALUES (
    'test',
    '$argon2id$v=19$m=19456,t=2,p=1$Ym9va3N0b3JlLXNlZWQtMDE$OYdc9cHWs2uGYUamgIZ46Empp9GxRah8zid4rmzSiPs'
);
