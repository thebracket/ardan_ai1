---
name: rust-service-docs
description: Apply Rust service documentation and defensive function-design rules. Use when editing Rust modules, structs, fields, or functions, adding or changing APIs, tightening precondition checks, or keeping RustDoc synchronized with implementation changes.
---

# Rust Service Documentation

Use this skill whenever implementation work changes public contracts or internal behavior that RustDoc should explain. Keep documentation synchronized after every edit, state side-effects and error conditions explicitly, and apply the rules below verbatim.

## Documentation

- Compile with `#![deny(missing_docs)]`
- Modules must always include a RustDoc header indicating what the module does.
- Structures must always feature a RustDoc header stating what the type is used for. All fields must be annotated with RustDoc.
- Functions must always feature a RustDoc header (minus example) clearly describing what the function does.
  - Functions must document their inputs and outputs. If a function can return errors, list the errors. If a function can panic, the documentation must state this fact.
- After EVERY edit, ensure that the relevant RustDoc remains uptodate.

## Defensive Function Design

- Check every input's preconditions at the beginning of the function.
- Prefer `let else` and clear error returns when checking preconditions.
- Prefer pure functions when possible. The RustDoc for pure functions must state that they are pure.
- If a function can be constified, do it.
- The RustDoc for functions MUST document any side-effects.
