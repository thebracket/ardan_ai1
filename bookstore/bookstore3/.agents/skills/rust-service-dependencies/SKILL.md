---
name: rust-service-dependencies
description: Apply Rust service dependency-selection and dependency-hygiene rules. Use when adding, upgrading, removing, auditing, or feature-trimming crates in a Rust workspace, or when investigating duplicate dependency versions, CVEs, and binary-size bloat.
---

# Rust Service Dependencies

Use this skill whenever `Cargo.toml` changes or a dependency review is part of the task. Treat the checklist below as required maintenance guidance and apply the rules verbatim.

## Dependencies

- Prefer common dependencies listed on `blessed.rs`
- Use `cargo update -n --verbose` to discover any outdated dependencies.
- Use `cargo machete` to find any unused dependencies and remove them.
- Use `cargo bloat` to identify features that are causing executable size bloat, and try to minimize feature flags.
- Use `cargo audit` to look for CVEs. Unmaintained crates are acceptable, as are CVEs with no mitigation or in paths that the program does not use.
- Use `cargo tree` to evaluate crate versions and try to normalize crate versions to minimize repeated crate inclusion.
