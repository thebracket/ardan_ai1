# Planning Steps

If we just dump the big plan into the beginning of the context window and tell Codex to get to work - it *might* work. It's very likely that as the context fills up with operational work for each item - and is then compacted - details will fade. Fading details means fading quality - and the result may not be great.

Instead, we want to do what an old-school project manager would do: break it up into actionable chunks, with a verification step. And then work through, *re-reading* the plan as we go.

> This is the precursor to "ralph loop" style development; that's coming later!

Ordinarily, once again - we'd have some human review, possibly at a team level. In some cases, that might
even include asking *other* coding agents to review the plan - and iterating back and forth until it
is complete. Once again, I'm not going to record a bunch of meetings - so let's LEEROY JENKINS!

We'll ask Codex (in a fresh context):

```
1. Read PLAN2.md. It represents the specification/plan for a bookstore service.
2. Please consider the order in which you would implement everything.
2. Add a section `# Implementation` to the end of the file.
3. Break the project down into SMALL steps.
  - Each step should be achievable in 5 minutes.
  - Start each step with an empty checkbox `[ ]` that will be changed to `[x]` once the task is done.
  - Give each step a name.
  - Describe *exactly* what needs to be done for this step, *in detail*.
  - Include a statement of what verification MUST be done for this step to be considered complete.

Example:
[ ] Setup Database Migrations for Authors
    In the migrations directory, create a migration `001_authors.sql` that contains the authors table.
    VERIFICATION: 1) The 001_authors.sql file exists. 2) The file includes `CREATE TABLE IF NOT EXISTS authors` and valid SQL.

You are writing these steps for an inexperienced junior programmer who needs explicit instructions.

Use the design guidelines provided in the rust-service-architecture skill and the skills to which it points.
```

We won't go over every step - but there's a lot of very detailed steps. It looks quite implementable! Some example steps (picked at random).

```markdown
[ ] Add Tracing Subscriber Setup
    In the server crate, add one startup function that initializes `tracing_subscriber` with an `EnvFilter`, a compact formatter, and file/line output. Use `info!` or `debug!` for normal startup messages, and reserve `warn!` or `error!` for real problems.
    VERIFICATION: 1) The server initializes `tracing_subscriber` before serving requests. 2) The logger honors `RUST_LOG`. 3) Local startup logs include file and line information.

[ ] Add Optional OpenTelemetry Setup
    Extend the tracing setup so it can emit OTEL spans when OTEL configuration is present, while still running cleanly when OTEL is not configured. Keep this optional so local development does not require an OTEL collector.
    VERIFICATION: 1) The code path for OTEL setup exists. 2) The service can still start without OTEL settings. 3) The README documents how to enable or disable the OTEL path.
```

So let's make it happen!
