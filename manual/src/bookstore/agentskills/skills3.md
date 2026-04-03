# Use The Type System

Our skills so far have focused on shaping the Rust service, but we're not really taking advantage of what Rust can do for you, yet.
One glaring omission is that Rust's type system is extremely robust, and can make entire categories of errors impossible.

## New Types/Strong Types

The ability to create new types is wonderful. With human coding, the sheer volume of typing - and remembering conversions - has
always been a burden.

### Identity Types

I personally never want to see another function that looks like this:

```rust
fn add_comment(order_id: i64, user_id: i64, comment: String) { .. }
```

It is far too easy to type `add_comment(user_id, order_id)` - and be none the wiser until it breaks (hopefully in testing). I've seen
plenty of human AND LLM developers make this mistake.

### Units of Measure

Units of measure (degrees/radians, inches/centimeters, bits-per-second/megabits-per-second) are far too easy to mess up. Rust makes
it easy to use the type system to make conversion errors impossible. Let's use it.

### TypeStates

When state can be logically encapsulated in a state machine, type states allow you to only offer conversions that make sense for the
current state. This is essential in embedded programming, and really useful when encoding business logic. It's also painful, syntax-wise.

### Type Conversion

Isn't it easy to use `as`, when you really should be using `into()` or `try_into()`? Let's enforce that!

### Checked Arithmetic

Let's also enforce checked arithmetic. Safety first!

## Teaching Codex

Let's encapsulate these lessons:

```
Please expand existing skills or create new ones as necessary to codify the following rules:

# New Types for Identity

Identity types (such as an order_id, user_id, book_id) should never be a bare integer. Instead of: `order_id: i64`, define:
struct OrderId(i64)

I never want to see:
fn add_comment(order_id: i64, user_id: i64, comment: String) { .. }

I want to see:
fn add_comment(order_id: OrderId, user_id: UserId, comment: String} { .. }

Do NOT make identity types convertible with one another.

# New Types for Units of Measure

It is far too easy to mess up degrees/radians, inches/centimeters, bits-per-second/megabits-per-second and similar units
of measure. Wrap these with an explicit new type, and implement conversion traits ONLY when conversions are logically
possible. For example, inches and centimeters are convertible - inches and gallons are not.

# TypeStates

Use the Type State pattern when encoding a state machine, or process that can be encoded as a state machine. Make state transitions
explicit. State transitions can also be a good opportunity to introduce debug! level tracing.

# Type Conversions

- Avoid using `as` for bare type conversion (and add a justification comment if you do).
- Prefer `into()` or `try_into()` for fallible conversion.

# Checked Arithmetic

- Unless an arithmetic operation is logically infallible, prefer checked (or when appropriate, saturating, etc.) arithmetic operations.
- If overflow is required, ALWAYS explicitly use the overflowing/wrapping version of arithmetic operators.
```

This created a new `rust-service-type-safety` skill.
