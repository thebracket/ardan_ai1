# Second Try - A Quick Scan

Let's take a quick look around the repo now (in `bookstore2`). A lot of our early criticisms have been corrected:

Item | Status | Comment
-----|--------|---------
SQL  | Good   | Idempotent, no keys stored.
Workspace | Good | There are now many workspace items with shared dependencies
Dependencies | Good | Audit is good, versions are current, bloat is greatly reduced
README | Good | The README is clear, states all configuration requirements. If anything, it's a little verbose now.
Error Handling | Mostly Good | Much clearer, proper use of `thiserror`.
Tracing | Good | Setup as requested, OpenTelemetry support present. `#[instrument]` is widely used.
Module Docs | Good | Every module has a header telling you what it does.
Struct Docs | Good | Every Struct is documented at both struct and field level.
Function Docs | Good | Every public function describes what it does, denotes purity or side-effects and arguments.
Architecture | Good | We request hexagonal architecture - and this looks a lot like hexagonal architecture.
`cargo clippy` | Good? | Appears good - but we caught it cheating!
`cargo check` | Good | All compiles

In other words - we've made a HUGE amount of progress, just by applying prompt constraints.

Let's take a look at what *isn't* so good:

Item | Status | Comment
-----|--------|---------
Unit Tests | Poor | There are 8 tests for the whole project. Very poor coverage. ZERO for the website.

## And the Funny Part?

I followed the instructions it provided. I copied `.env.example` to `.env`, commented out OTEL - it's optional, and I don't
need it for a quick run. Ran `cargo run -p bookstore-server` and was greeted with:

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
     Running `target/debug/bookstore-server`
```

And **nothing else**. It hangs on start-up, and never runs. I thought that perhaps it wasn't logging start-up, but my browser
wouldn't connect to the specified URL.

> So much beautiful Rust, and it doesn't even run.

Let's try a little debugging.
