# First Try - Rust Rules

There are a few other steps that experienced Rust programmers include in their workflow. Let's add them to our lessons!

The first is to make sure that we *always* run `cargo check` (compilation), `cargo test` (unit tests), and `cargo clippy` (linter), and
apply the results.

## Defensive Function Design

Defensive design is imperative. You want your functions to check their pre-conditions, and fail fast. This has the added benefit
of forcing the LLM to consider failure modes when creating functions.

## Lessons Learned

- Defensive Function Design
  - Check every input's preconditions at the beginning of the function.
  - Prefer `let else` and clear error returns when checking preconditions.
  - Prefer pure functions when possible. The RustDoc for pure functions must state that they are pure.
  - If a function can be constified, do it.
  - The RustDoc for functions MUST document any side-effects.
- Build/Test Rules:
  - ALWAYS use `cargo check` to test compilation. The project MUST compile with no warnings.
  - ALWAYS use `cargo test` to ensure that unit tests are working.
  - ALWAYS use `cargo clippy` and apply changes to ensure idiomatic Rust.

