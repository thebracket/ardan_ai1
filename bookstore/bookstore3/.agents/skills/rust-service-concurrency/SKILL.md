---
name: rust-service-concurrency
description: Apply Rust service concurrency, actor-model, synchronization, and safe-global-access rules. Use when choosing channel crates, structuring in-process service communication, designing actors, deciding between `Mutex` and `RwLock`, or exposing shared global state safely in a Rust backend.
---

# Rust Service Concurrency

Use this skill when a Rust service change affects in-process coordination, actor boundaries, synchronization, or safe access to shared state. Prefer channels and actor-style communication over shared mutable state.

## Channel Selection

- Channel selection. Prefer `flume` or `crossbeam-channel` for high-performance channels.

## Actor Model

- Favor the actor model - communicate don't share.
  - When services interact with one another inside a process, communicate with channels.
  - Channels should follow the command pattern, with commands defined in a well-contained enum.
  - Callbacks should use `oneshot`.
  - Actors should hide their internal operation and expose functions to call the actor.
  - Actors should store the Sender locally.
  - Robustness: Should an actor terminate, it should rebuild the channel, replace the stored Sender, and try to continue. This should log an error.
  - Within a channel, shared state can be local to the actor and should not need Mutex (or RwLock) protection.

## Synchronization and Shared Ownership

- Prefer Mutex over RwLock.
- Use `parking_lot` for synchronous Mutex and RwLock.
- NEVER make a static variable public - use accessor functions that enforce safety.
- If a variable is cloned repeatedly, make sure that it's an Arc or other type *designed* to be cloned.
