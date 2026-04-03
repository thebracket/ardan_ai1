---
name: rust-service-type-safety
description: Apply Rust domain type-safety rules for statuses, IDs, units of measure, typestates, conversions, and arithmetic. Use when modeling identifiers, statuses, or units, tightening function signatures, encoding state machines, replacing unsafe `as` casts, or making arithmetic behavior explicit in a Rust service.
---

# Rust Service Type Safety

Use this skill when a Rust change should make invalid states or mismatched values unrepresentable. Prefer explicit newtypes, explicit state transitions, explicit conversion APIs, and explicit arithmetic behavior.

## Status Modeling

- Don't encapsulate status as text, use enums whenever possible.

## New Types for Identity

Identity types (such as an order_id, user_id, book_id) should never be a bare integer. Instead of: `order_id: i64`, define:

```rust
struct OrderId(i64);
```

I never want to see:

```rust
fn add_comment(order_id: i64, user_id: i64, comment: String) { .. }
```

I want to see:

```rust
fn add_comment(order_id: OrderId, user_id: UserId, comment: String) { .. }
```

Do NOT make identity types convertible with one another.

## New Types for Units of Measure

It is far too easy to mess up degrees/radians, inches/centimeters, bits-per-second/megabits-per-second and similar units of measure. Wrap these with an explicit new type, and implement conversion traits ONLY when conversions are logically possible. For example, inches and centimeters are convertible - inches and gallons are not.

## TypeStates

Use the Type State pattern when encoding a state machine, or process that can be encoded as a state machine. Make state transitions explicit. State transitions can also be a good opportunity to introduce debug! level tracing.

## Type Conversions

- Avoid using `as` for bare type conversion (and add a justification comment if you do).
- Prefer `into()` or `try_into()` for fallible conversion.

## Checked Arithmetic

- Unless an arithmetic operation is logically infallible, prefer checked (or when appropriate, saturating, etc.) arithmetic operations.
- If overflow is required, ALWAYS explicitly use the overflowing/wrapping version of arithmetic operators.
