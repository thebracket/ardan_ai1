# First Try - Architecture

The LLM did a decent job of picking an architecture (since we didn't specify one), but it's confusing - and not really great
for maintenance.

In this section, we're going to create an architecture specification.

```markdown
## Architecture

- Create a Rust workspace.
  - The "parent" item should be a warning that you probably intended to run a named item.
  - Share dependencies as workspace dependencies when possible.
- Prefer many crates. Group similar functionality together.
  - For example, separating data-layer items into a crate and external API operations into a crate.
- Prefer slim `main.rs` and `lib.rs` files that perform setup and call into child modules.
- Group related items into `file.rs` and `file/thing.rs` style modules. Nesting is ok.
- Keep files and functions short.
- Executable crates should define a `main.rs` and a `lib.rs` IF they offer services. `lib.rs` should include implementations for calling the service externally.
- Always assume that web service designs MAY be extended in the future to include gRPC, NATS or other connection types. Design for code reuse.
- Follow the principles of Data-Driven Design and Hexagonal Architecture:
  - The domain core is pure business logic. Entities (structs) and ports (traits) with zero dependencies on actual storage such as sqlx or serde.
  - The application layer orchestrates domain logic, but does not contain business rules.
  - Infrastructure (adapters) provide concrete implementation.
  - Prefer compile-time dependency injection.
  - EVERY layer defines their own error types.
- Do Not Repeat Yourself. Any code that is duplicated more than twice should be combined, unless it is VERY small.
- Always remove dead code.
```
