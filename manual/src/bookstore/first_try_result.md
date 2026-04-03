# First Try - Results

> Codex worked for about 25 minutes. I spent about 10 minutes planning, and would have probably needed an afternoon to put this together by-hand (in reality, I'd be faster than that because I have plenty of examples to work from).

Humorously, while it was working - I noticed that it tried to use `PHP`. Very strange. Presumably, there's a lot of PHP examples of bookstores.

![](./book_php.png)

So let's have a look (it's in `bookstore/bookstore1` in the repo).

## First Impressions

The file layout looks promising:

```
.
├── Cargo.lock
├── Cargo.toml
├── docker-compose.yml
├── Dockerfile
├── migrations
│   └── 0001_init.sql
├── src
│   ├── admin.rs
│   ├── api.rs
│   ├── auth.rs
│   ├── config.rs
│   ├── db.rs
│   ├── error.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── models.rs
│   ├── state.rs
│   └── templates
└── templates
    ├── admin_edit.html
    ├── admins.html
    ├── author_edit.html
    ├── authors.html
    ├── base.html
    ├── book_edit.html
    ├── books.html
    └── login.html
```

`cargo check` compiles the system successfully. `cargo test` indicates that 5 unit tests were run, and finished succesfully, and `cargo clippy` didn't report any immediate issues.

So the first impression from glancing at the repository is positive.

## Testing It

The admin looks quite nice (and amusingly like an Anthropic page):

![](./bookstore1_login.png)

And a quick click-around indicates that it works!

![](./bookstore1_editor.png

The web interface would fail pretty badly once you have thousands of books and authors (since it's loading them all and putting them on the
edit page) -- but that's a scaling nitpick. We've got a pretty decent prototype out of a simple prompt.

Let's go through what it's created, and learn how to do better.

![](./slow_debug.jpg)

> Human-in-the-loop review is hard to avoid. Once you have a *perfect* process, it might be avoidable. But remember, you are guaranteed a certain amount of halucination and failure; so unless you test *everything*, you can't be sure that errors will gradually multiply in your project, creating a mountain of future technical debt. Unfortunately, human review is often the slowest part.
