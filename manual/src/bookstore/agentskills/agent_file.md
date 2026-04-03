# A Good AGENTS.md File

[Following OpenAI's best practices guide](https://developers.openai.com/codex/guides/agents-md), you eventually want to consider having
multiple `AGENTS.md` files. The files are hierarchical:

* A global file in `~/.codex/AGENTS.md` applies to ALL sessions. It should only have instructions you ALWAYS want relayed to your agent.
* One at the TOP of the repository is global to that repository. Repo-wide instructions live here.
* Each sub-project (crate) can have its own `AGENTS.md` file, with per-project instructions.

Since the global file will be injected repeatedly, you typically want to limit its scope. You should include a name and quick decription
of the project (to ground the LLM in your objective). Anything required to let the agent execute your project (Docker instructions,
build environment, etc.), any global testing instructions all belong in there. For large projects, layout summaries - often pointing
to a dedicated LAYOUT.md file - can help both you and the LLM navigate the project without needing to spawn quite so many
search tools.

The coding agent can also help you keep AGENTS.md uptodate - but must be instructed to do so.

Let's build an `AGENTS.md` file for our bookstore project (we're going to make another one in `bookstore3`):

```markdown
# Bookstore Service

This service provides an example back-end for a bookstore. It is written in Rust, uses Axum and SQLite.
It is a Rust workspace.

## Layout

Maintain an accurate list of crates in LAYOUT.md. Always update the layout if crates change.

## Dev Environment
- You may test with regular Rust tooling.
- You should test completed features in Docker.

## Testing
- Workspace tests are available with `cargo test --workspace`.
- End-to-end tests should be performed by interacting with Docker.
```

I've kept it deliberately short. Just enough to indicate the platform, that a layout should
be updated, and that the agent should *use* the Docker stuff we've been asking for (and have
quietly not touched yet!).
