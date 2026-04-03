# Promoting Taste

One thing LLM's don't have is good taste. There's a reason for that: they are the sum of the data they ingested, and taste
varies. Worse, unless constrained --- which is what the skills are really doing, constraining the search space --- they will
tend towards the most popular choices when left to predict what you want.

When you implement taste-related skills for your projects and your company projects, you should carefully consider what
YOU need. There is no "one size fits all" answer!

So for this section, I'm going to ask Codex to extend the skills in ways that I personally prefer in my projects.

```
Please either extend existing workspace skills or create new ones to help capture the following preferences
in rust service projects.

- Don't encapsulate status as text, use enums whenever possible.
- Channel selection. Prefer `flume` or `crossbeam-channel` for high-performance channels.
- Favor the actor model - communicate don't share.
  - When services interact with one another inside a process, communicate with channels.
  - Channels should follow the command pattern, with commands defined in a well-contained enum.
  - Callbacks should use `oneshot`.
  - Actors should hide their internal operation and expose functions to call the actor.
  - Actors should store the Sender locally.
  - Robustness: Should an actor terminate, it should rebuild the channel, replace the stored Sender, and try to continue. This should log an error.
  - Within a channel, shared state can be local to the actor and should not need Mutex (or RwLock) protection.
- Prefer Mutex over RwLock.
- Use `parking_lot` for synchronous Mutex and RwLock.
- NEVER make a static variable public - use accessor functions that enforce safety.
- If a variable is cloned repeatedly, make sure that it's an Arc or other type *designed* to be cloned.
- Minimize allocations: prefer CowString over String if the String *might* mutate.
- Minimize mutability: keep mutable sections as small as possible.
- Prefer zero-copy techniques.
- Avoid allocation in any busy code. Prefer pre-allocated variants of containers.
- Prefer iterators over for loops when possible.
- Add `#[inline]`` (NOT `always`) to functions called from a hot loop.
- Prefer many small functions to one large function. Functions that won't fit on a single screen are a code smell.
- Prefer descriptive variable names to short variable names, except for loop counters (`i` is fine for that).
```
