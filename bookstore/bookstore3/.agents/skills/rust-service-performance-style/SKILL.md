---
name: rust-service-performance-style
description: Apply Rust service allocation, mutability, hot-path, and implementation-style preferences. Use when reducing allocations, tightening mutability, improving zero-copy behavior, refactoring loops or hot paths, or enforcing small-function and naming conventions in Rust service code.
---

# Rust Service Performance Style

Use this skill when a Rust service change touches allocations, mutability, loop structure, hot paths, or local code shape. Prefer explicit performance choices and small, readable functions.

## Allocation and Data Movement

- Minimize allocations: prefer CowString over String if the String *might* mutate.
- Prefer zero-copy techniques.
- Avoid allocation in any busy code. Prefer pre-allocated variants of containers.

## Mutability and Iteration

- Minimize mutability: keep mutable sections as small as possible.
- Prefer iterators over for loops when possible.

## Hot Path Functions

- Add `#[inline]` (NOT `#[inline(always)]`) to functions called from a hot loop.

## Code Shape

- Prefer many small functions to one large function. Functions that won't fit on a single screen are a code smell.
- Prefer descriptive variable names to short variable names, except for loop counters (`i` is fine for that).
